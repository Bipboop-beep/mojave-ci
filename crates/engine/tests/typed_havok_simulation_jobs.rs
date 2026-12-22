//! Differential fixtures for Havok simulation jobs.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
trait FloatDiff {
    fn havok_float(self) -> Self;
}
impl FloatDiff for engine_core::typed::diff::Diff {
    fn havok_float(self) -> Self {
        self.family(&engine_typed::havok::HAVOK)
            .control_words(ROUNDING_BY_THREAD)
            .allow_nan_payloads()
            .max_calls(2000)
    }
}

mod hkpcpukdtreeraycastjob_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpukdtreeraycastjob_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_HIT_OUTPUT: u32 = 0x009c_1aa0;

    const OUTPUT_ARRAY_INIT: u32 = 0x00d9_8390;

    const OUTPUT_ARRAY_RESET: u32 = 0x00d9_8300;

    struct Bundle {
        this: u32,
        hit: u32,
    }

    const CAST_SLOT: u32 = 0x0900_1028;

    const FILTER_SLOT: u32 = 0x0900_1004;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    pub(crate) fn set_floats(e: &mut Engine, addr: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn hkp_kd_tree_cpu_broadphase_bundle_cast_collector_add_mid_phase_hit() {
        Diff::new(entry!(0x00e4_de10, hkpcpukdtreeraycastjob_agent::hkp_kd_tree_cpu_broadphase_bundle_cast_collector_add_mid_phase_hit(Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{

        let zero_flag: u8 = 0;
let filter_verdict: Option<u8> =  Some(1);


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let matrix = e.mem.alloc(0x40);
        set_floats(e, matrix, [2.0, 0.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x10, [0.0, 3.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x20, [0.0, 0.0, 4.0, 0.0]);
        set_floats(e, matrix + 0x30, [1.0, 1.0, 1.0, 0.0]);
        let sink = log.clone();
        e.register_double(CAST_SLOT, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)));
            words.extend((0..24).map(|lane| e.mem.u32(a[2] + 4 * lane)));
            sink.borrow_mut().push((CAST_SLOT, words));

            for (k, fraction) in [0.5f32, 1.0, 0.25, 0.1].into_iter().enumerate() {
                let block = a[3] + 0x50 * k as u32;
                set_floats(e, block, [1.0, 2.0, 3.0, 0.0]);
                e.mem.set_f32(block + 0x10, fraction);
                e.mem.set_u32(block + 0x14, 0x100 + k as u32);
            }
            Ret::default()
        });
        log_double(e, &log, OUTPUT_ARRAY_INIT, 0);
        log_double(e, &log, OUTPUT_ARRAY_RESET, 0);

        let sink = log.clone();
        e.register_double(COPY_HIT_OUTPUT, move |e, a| {
            sink.borrow_mut().push((COPY_HIT_OUTPUT, a.to_vec()));
            for word in 0..0x14 {
                let value = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, value);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let object = object_with_slots(e, &[(0x28, CAST_SLOT)]);
        let hit = e.mem.alloc(0x10);
        e.mem.set_u32(hit, object);
        e.mem.set_u32(hit + 8, matrix);
        let bundle = e.mem.alloc(0xb0);
        for (i, offset) in [0x00, 0x10, 0x30, 0x40, 0x60, 0x70, 0x90, 0xa0]
            .into_iter()
            .enumerate()
        {
            let i = i as f32;
            set_floats(
                e,
                bundle + offset,
                [i + 1.0, 2.0 * i + 1.0, 3.0 * i + 1.0, 0.0],
            );
        }
        let context = e.mem.alloc(0x100);
        let hits = e.mem.alloc(0x180);
        e.mem.set_u32(context + 0xc4, hits);
        e.mem.set_u8(context + 0xc0, zero_flag);
        let this = e.mem.alloc(0x90);
        e.mem.set_u32(this + 8, bundle);
        e.mem.set_u32(this + 0xc, context);
        if let Some(verdict) = filter_verdict {
            let answer = e.mem.alloc(4);
            e.mem.set_u8(answer, verdict);
            log_double(e, &log, FILTER_SLOT, answer);
            let filter_vtable = e.mem.alloc(0x10);
            e.mem.set_u32(filter_vtable + 4, FILTER_SLOT);
            let filter = e.mem.alloc(0x40);
            e.mem.set_u32(filter + 0x14, filter_vtable);
            e.mem.set_u32(this + 4, filter);
        }
        let b = Bundle{
            this,
            hit,

        };
        e.mem.set_u32(b.hit, 0);
args![b.this, b.hit, 7u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkpcpuworldraycastjob_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpuworldraycastjob_agent;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    pub(crate) fn set_floats(e: &mut Engine, addr: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    const CAST_SLOT: u32 = 0x0900_1020;

    const COLLECT_SLOT: u32 = 0x0900_1024;

    struct Cast {
        this: u32,
        out: u32,
        hit: u32,
    }

    const FILTER_SLOT: u32 = 0x0900_1004;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn a_null_object_only_clears_the_output_byte() {
        Diff::new(entry!(0x00df_8aa0, hkpcpuworldraycastjob_agent::a_null_object_only_clears_the_output_byte(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{

        let object_present: bool = false;
let verdict: u8 =  1;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let answer = e.mem.alloc(4);
        e.mem.set_u8(answer, verdict);
        log_double(e, &log, FILTER_SLOT, answer);
        let filter_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(filter_vtable + 4, FILTER_SLOT);
        let filter = e.mem.alloc(0x40);
        e.mem.set_u32(filter + 0x14, filter_vtable);
        let list = e.mem.alloc(0x50);
        e.mem.set_u32(list + 0x34, 2);
        let entries = e.mem.alloc(0x180);
        let matrix = e.mem.alloc(0x40);
        set_floats(e, matrix, [2.0, 0.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x10, [0.0, 3.0, 0.0, 0.0]);
        set_floats(e, matrix + 0x20, [0.0, 0.0, 4.0, 0.0]);
        set_floats(e, matrix + 0x30, [1.0, 1.0, 1.0, 0.0]);
        let ray = e.mem.alloc(0x20);
        set_floats(e, ray, [3.0, 5.0, 7.0, 0.0]);
        set_floats(e, ray + 0x10, [5.0, 9.0, 13.0, 0.0]);
        let object = object_with_slots(e, &[(0x20, CAST_SLOT), (0x24, COLLECT_SLOT)]);
        let hit = e.mem.alloc(0x10);
        e.mem.set_u32(hit, if object_present { object } else { 0 });
        e.mem.set_u32(hit + 8, matrix);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x10, filter);
        e.mem.set_f32(this + 0x14, 1.0);
        e.mem.set_u32(this + 0x1c, list);
        e.mem.set_u32(this + 0x20, ray);
        e.mem.set_u32(this + 0x24, entries);
        e.mem.set_u32(this + 0x28, entries);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 0xff-case.word(0) as u8);
        let c = Cast{
            this,
            out,
            hit,

        };
args![c.this, c.out, c.hit].to_vec()
}).run().assert_same();
    }
}
mod hkpcpubroadphasejob_broad_phase_job {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpubroadphasejob_broad_phase_job;
    const ADD_PAIRS: u32 = 0x00cf_7080;

    const ALLOCATE_SECTORS: u32 = 0x00d9_6530;

    const FIND_PAIRS: u32 = 0x00d0_c030;

    pub(crate) const FINISH_ADD_AND_GET_NEXT_JOB: u32 = 0x00d0_5020;

    const FIRE_IMPULSE_LIMIT_BREACHED: u32 = 0x00d0_1700;

    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PREPARE_ENTITY: u32 = 0x00cb_5480;

    const REMOVE_PAIRS: u32 = 0x00cf_70f0;

    const ALLOCATOR: u32 = 0x0900_0000;

    const BUFFER_ALLOCATOR: u32 = 0x0910_0000;

    const SECOND: u32 = 0x99;

    pub(crate) const LOCK_ISLAND: u32 = 0x00c9_11d0;

    pub(crate) const UNLOCK_ISLAND: u32 = 0x00c9_1210;

    #[test]
    fn hk_cpu_broad_phase_job() {
        Diff::new(entry!(
            0x00d9_3ba0,
            hkpcpubroadphasejob_broad_phase_job::hk_cpu_broad_phase_job(
                Ptr, u32, Ptr
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[0, 1]),
            engine_core::typed::diff::Input::Of(&[0, 1, 2, 3]),
            engine_core::typed::diff::Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(32);
            e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
            e.register_double(0x00d0_4e80, |_, _| 0x55u32.into_ret());
            // Followers enter after the leader publishes the ready flag.
            let (threads, counter, flag) =
                [(1u32, 1u32, 1u8), (2, 2, 1), (2, 1, 2), (4, 3, 2)][case.word(1) as usize];
            let found = (2 + case.word(0), 1u32);
            let grant = case.word(2);
            let top = e.mem.alloc(0x2000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, top);
            let allocator = e.mem.alloc(64);
            let vt = e.mem.alloc(64);
            e.mem.set_u32(allocator, vt);
            for slot in (0..64u32).step_by(4) {
                e.mem.set_u32(vt + slot, ALLOCATOR + slot);
                e.register_double(ALLOCATOR + slot, |_, _| Ret::default());
            }
            let buffer_allocator = e.mem.alloc(64);
            let vt = e.mem.alloc(64);
            e.mem.set_u32(buffer_allocator, vt);
            for slot in (0..64u32).step_by(4) {
                e.mem.set_u32(vt + slot, BUFFER_ALLOCATOR + slot);
                e.register_double(BUFFER_ALLOCATOR + slot, |_, _| Ret::default());
            }
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(router + 0x18, buffer_allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR + 0x24, move |_, _| Ret {
                eax: grant,
                ..Ret::default()
            });
            e.register_double(PREPARE_ENTITY, move |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(LOCK_ISLAND, move |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(UNLOCK_ISLAND, move |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(REMOVE_PAIRS, move |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(ADD_PAIRS, move |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(ALLOCATE_SECTORS, move |_, _| Ret {
                eax: 0xabc0,
                ..Ret::default()
            });
            e.register_double(FINISH_ADD_AND_GET_NEXT_JOB, move |_, _| Ret {
                eax: 0x66,
                ..Ret::default()
            });
            e.register_double(FIND_PAIRS, move |e, a| {
                e.mem.set_u32(a[3] + 4, found.0);
                e.mem.set_u32(a[4] + 4, found.1);
                Ret::default()
            });
            e.register_double(FIRE_IMPULSE_LIMIT_BREACHED, |_, _| Ret::default());
            e.register_double(INTERLOCKED_EXCHANGE_ADD, move |e, a| {
                let old = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], old.wrapping_add(a[1]));
                Ret {
                    eax: old,
                    ..Ret::default()
                }
            });
            let world = e.mem.alloc(0x400);
            e.mem.set_u32(world + 0x33c, 4);
            e.mem.set_u32(world + 0x64, 0x6400);
            e.mem.set_u32(world + 0x7c, 0x7000);
            e.mem.set_u32(world + 0xe0, 8);
            for word in 0..4 {
                e.mem.set_u32(world + 0x1d0 + 4 * word, 0xa1 + word);
            }
            let owner = e.mem.alloc(0x120);
            e.mem.set_u32(owner, world);
            e.mem.set_u32(owner + 0x110, 0x1100);
            let island_holder = e.mem.alloc(0x100);
            e.mem.set_u32(island_holder + 0xcc, 0x1515);
            let hub = e.mem.alloc(8);
            e.mem.set_u32(hub, island_holder);
            let entity = e.mem.alloc(0x100);
            e.mem.set_u32(entity + 0x48, hub);
            e.mem.set_u32(entity + 0x4c, 0x4c4c);
            e.mem.set_u32(entity + 0x58, 0x58585);
            e.mem.set_u32(entity + 0x5c, 0x5c5c);
            let group = e.mem.alloc(0x100);
            e.mem.set_u32(group + 8, 1);
            e.mem.set_u32(group + 0xc, counter);
            e.mem.set_u32(group + 0x10, threads);
            e.mem.set_u8(group + 0x20, flag);
            let job = e.mem.alloc(0x80);
            e.mem.set_u32(job + 0x14, entity);
            e.mem.set_u32(job + 0x18, group);

            args![owner, SECOND, job].to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00d0_c030,
            0x00c9_11d0,
            0x00cf_70f0,
            0x00cf_7080,
            0x00c9_1210,
            0x00d0_4e80,
        ])
        .run()
        .assert_same();
    }
}
mod hkpcylindershape_dispatch {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcylindershape_dispatch;
    const EPSILON: u32 = 0x0104_da4c;

    const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;

    const FOUR_DOUBLE: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const ID_ANGLE_SCALE: u32 = 0x011b_5be4;

    const INDEX_BIAS: u32 = 0x0103_c7c8;

    const INDEX_OFFSET: u32 = 0x011b_5be8;

    const INDEX_SLOPE: u32 = 0x011b_5be0;

    const LANE_MASK: u32 = 0x010c_bfc0;

    const LARGE_DISTANCE: u32 = 0x0104_da48;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONES: u32 = 0x010e_c7f0;

    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;

    const SEARCH_LIMIT: u32 = 0x0105_6528;

    const SEARCH_STEP: u32 = 0x0101_6408;

    const THREE: u32 = 0x0101_7718;

    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;

    const ZERO: u32 = 0x0101_1d78;

    #[test]
    fn the_search_stops_at_the_first_step_that_rounds_to_one() {
        Diff::new(entry!(0x00d5_71d0, hkpcylindershape_dispatch::the_search_stops_at_the_first_step_that_rounds_to_one() -> f32)).havok_float()

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                e.set_global(HALF, 0.5f32);
                e.set_global(ZERO, 0.0f32);
                e.set_global(THREE, 3.0f32);
                e.set_global(MINUS_ONE, -1.0f32);
                e.set_global(EPSILON, f32::from_bits(0x3400_0000));
                e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
                e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
                e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
                e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
                e.set_global(INDEX_OFFSET, -1.0f32);
                e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
                e.set_global(HALF_DOUBLE, 0.5f64);
                e.set_global(FOUR_DOUBLE, 4.0f64);
                e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
                e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
                for lane in 0..4 {
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                    e.mem
                        .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
                }

                e.set_global(SEARCH_STEP, f64::from(0.01f32+case.word(0) as f32*0.01));
                e.set_global(SEARCH_LIMIT, 1.1f32);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpcpuworldraycastjob_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpuworldraycastjob_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CAST_BLOCK_FIRST: u32 = 0x00e2_b070;

    const CAST_BLOCK_KD_TREE: u32 = 0x00e2_acf0;

    const CAST_BLOCK_SECOND: u32 = 0x00e2_b510;

    const CAST_BUNDLES_FIRST: u32 = 0x00e2_c8a0;

    const CAST_BUNDLES_SECOND: u32 = 0x00e2_cc30;

    const FRACTION_LIMIT: u32 = 0x0101_2068;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REPLACEMENT_DIRECTION: u32 = 0x010c_7170;

    const ZERO_DIRECTION: u32 = 0x0126_7e30;

    const ZERO_INVERSE: u32 = 0x010c_d670;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    fn world_rig<'a>(e: &'a mut Engine) -> World<'a> {
        let (e, rig) = job_rig(e);
        for lane in 0..4 {
            e.mem.set_u32(ZERO_DIRECTION + 4 * lane, 0);
            e.mem.set_f32(REPLACEMENT_DIRECTION + 4 * lane, 1.0);
            e.mem.set_u32(ZERO_INVERSE + 4 * lane, 0x7100_0000 + lane);
        }
        e.mem.set_f32(FRACTION_LIMIT, 3.0);
        let allocator = logging_object(e, &rig.log, ALLOCATOR);
        let top_block = e.mem.alloc(0x400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, top_block);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let rays = e.mem.alloc(0x80);
        set_floats(e, rays, [1.0, 2.0, 3.0, 0.0]);
        set_floats(e, rays + 0x10, [3.0, 2.0, 7.0, 0.0]);
        set_floats(e, rays + 0x40, [0.0, 0.0, 0.0, 0.0]);
        set_floats(e, rays + 0x50, [1.0, 1.0, 1.0, 0.0]);
        let blocks = e.mem.alloc(0x200);
        let world = 0x1111_0000;
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(owner + 0xc, world);
        let job = e.mem.alloc(0x60);
        for (offset, value) in [
            (0x1c, owner),
            (0x24, rays),
            (0x28, 2),
            (0x2c, blocks),
            (0x30, 2),
            (0x38, 0x138),
            (0x3c, 0x13c),
            (0x40, 0),
        ] {
            e.mem.set_u32(job + offset, value);
        }
        World { e, rig, job }
    }

    const ALLOCATOR: u32 = 0x0900_0000;

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    struct World<'a> {
        e: &'a mut Engine,
        rig: JobRig,
        job: u32,
    }

    pub(crate) fn job_rig(e: &mut Engine) -> (&mut Engine, JobRig) {
        let e = engine(e);
        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        (e, JobRig { log })
    }

    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    pub(crate) fn set_floats(e: &mut Engine, addr: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) struct JobRig {
        pub(crate) log: Log,
    }

    pub(crate) fn engine(e: &mut Engine) -> &mut Engine {
        e.map(0x0100_0000, 0x0030_0000);
        e
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;

    #[test]
    fn hk_cpu_world_ray_cast_job() {
        Diff::new(entry!(0x00df_8df0, hkpcpuworldraycastjob_geometry::hk_cpu_world_ray_cast_job(u32, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).goes_by_address(&[0x00e2_abf0, CAST_BUNDLES_FIRST, CAST_BUNDLES_SECOND]).setup(|e,case|{


        let w = world_rig(e);


        let sink = w.rig.log.clone();
        w.e.register_double(CAST_BUNDLES_FIRST, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..16).map(|word| e.mem.u32(a[1] + 4 * word)));
            for k in 0..4 {
                let output = a[4] + 0x80 * k;
                words.extend((0..8).map(|word| e.mem.u32(output + 4 * word)));
                words.extend((0..4).map(|word| e.mem.u32(output + 0x70 + 4 * word)));
            }
            sink.borrow_mut().push((CAST_BUNDLES_FIRST, words));
            Ret::default()
        });
        log_double(w.e, &w.rig.log, CAST_BUNDLES_SECOND, 0);
        for target in [CAST_BLOCK_FIRST, CAST_BLOCK_SECOND, CAST_BLOCK_KD_TREE] {
            let sink = w.rig.log.clone();
            w.e.register_double(target, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|word| e.mem.u32(a[3] + 4 * word)));
                sink.borrow_mut().push((target, words));
                Ret::default()
            });
        }
args![0x99u32+case.word(0), w.job].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00d0_4e80]).run().assert_same();
    }
}
mod hkpcylindershape_geometry {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcylindershape_geometry;

    const CONVEX_RADIUS: u32 = 0x10;

    const CYLINDER_RADIUS: u32 = 0x14;

    const DIRECTION_U: u32 = 0x40;

    const DIRECTION_V: u32 = 0x50;

    const EPSILON: u32 = 0x0104_da4c;

    const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;

    const FOUR_DOUBLE: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const ID_ANGLE_SCALE: u32 = 0x011b_5be4;

    const INDEX_BIAS: u32 = 0x0103_c7c8;

    const INDEX_OFFSET: u32 = 0x011b_5be8;

    const INDEX_SLOPE: u32 = 0x011b_5be0;

    const LANE_MASK: u32 = 0x010c_bfc0;

    const LARGE_DISTANCE: u32 = 0x0104_da48;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONES: u32 = 0x010e_c7f0;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const RADIUS_FACTOR: u32 = 0x18;

    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;

    const THREE: u32 = 0x0101_7718;

    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const VERTEX_A: u32 = 0x20;

    const VERTEX_B: u32 = 0x30;

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    fn cylinder(e: &mut Engine, convex_radius: f32, factor: f32) -> Ptr {
        let this = e.mem.alloc(0x60);
        e.mem.set_f32(this + CONVEX_RADIUS, convex_radius);
        e.mem.set_f32(this + CYLINDER_RADIUS, 1.0);
        e.mem.set_f32(this + RADIUS_FACTOR, factor);
        store_vec(e, this + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + VERTEX_B, [0.0, 0.0, 2.0, 0.0]);
        store_vec(e, this + DIRECTION_U, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + DIRECTION_V, [0.0, 1.0, 0.0, 0.0]);
        Ptr::new(this)
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            ret(stream)
        });
        stream
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    #[test]
    fn hkp_cylinder_shape_cast_ray_impl() {
        Diff::new(entry!(0x00d5_7d50, hkpcylindershape_geometry::hkp_cylinder_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr)).havok_float().goes_by_address(&[0x00ed_2808,0x00ed_2795,0x00ed_5ae4,0x00ed_5abb,0x00ec_6040]).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2])])
            .setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(EPSILON, f32::from_bits(0x3400_0000));
        e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
        e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
        e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
        e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
        e.set_global(INDEX_OFFSET, -1.0f32);
        e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
        e.set_global(HALF_DOUBLE, 0.5f64);
        e.set_global(FOUR_DOUBLE, 4.0f64);
        e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
        e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem
                .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
        }

let (from, to, hit_fraction, key_index) = if case.word(0) == 2 {
            ([0.13, 0.27, 3.71, 0.0], [-0.19, -0.23, -1.13, 0.0], 0.93, 3)
        } else {
            ([5.13, 0.27, 1.19, 0.0], [-4.87, -0.31, 0.83, 0.0], 0.93, 3 + case.word(0))
        };

        let this = cylinder(e, 0.17, 0.73);
        let _stream = profile_stream(e);
        let input = e.mem.alloc(0x30);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        let output = e.mem.alloc(0x50);
        e.mem.set_f32(output + 0x10, hit_fraction);
        e.mem.set_u32(output + 0x40, key_index);
        let result = e.mem.alloc(8);

args![this, result, input, output].to_vec()
}).run().assert_same();
    }
}
mod hkpdisableentitycollisionfilter_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpdisableentitycollisionfilter_geometry;
    use engine_typed::havok::HAVOK;
    #[test]
    fn entity_list_walk_disables_a_match_on_either_address() {
        Diff::new(entry!(0x00e4_67d0, hkpdisableentitycollisionfilter_geometry::entity_list_walk_disables_a_match_on_either_address(Ptr, Ptr, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(8);
        e.mem.set_u32(data, 0x1000);
        e.mem.set_u32(data + 4, 0x2000);
        e.mem.set_u32(this + 0x2c, data);
        e.mem.set_u32(this + 0x30, 2);
let (this,first,second,) = (this, if case.word(0)==0 {0x1010}else{0}, if case.word(0)==0 {0}else{0x2010},);

        let result = e.mem.alloc(8);
        e.mem.set_u8(result, 0x55);
args![this, result, first, second].to_vec()
}).run().assert_same();
    }
}
mod hkpcpubuildjacobiansjob_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpubuildjacobiansjob_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const BUILD_ATOMS_JACOBIAN: u32 = 0x00d6_f460;

    const BUILD_CONTACT_JACOBIAN: u32 = 0x00d7_2190;

    pub(crate) struct JobRig {
        pub(crate) log: Log,
    }

    fn builders(e: &mut Engine, rig: &JobRig) {
        for address in [BUILD_CONTACT_JACOBIAN, BUILD_ATOMS_JACOBIAN] {
            let sink = rig.log.clone();
            e.register_double(address, move |e, a| {
                let (input, cursor_cell) = if address == BUILD_CONTACT_JACOBIAN {
                    (a[1], a[3])
                } else {
                    (a[2], a[3])
                };
                let mut words = a.to_vec();
                for offset in [0x30, 0x34, 0x38, 0x3c, 0x60, 0x64, 0x6c, 0x70, 0x74] {
                    words.push(e.mem.u32(input + offset));
                }
                sink.borrow_mut().push((address, words));
                let cursor = e.mem.u32(cursor_cell);
                e.mem.set_u32(cursor_cell, cursor + 0x10);
                Ret::default()
            });
        }
    }

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;

    #[test]
    fn hk_cpu_build_jacobians_job() {
        Diff::new(entry!(0x00d9_4a80, hkpcpubuildjacobiansjob_group::hk_cpu_build_jacobians_job(Ptr, u32, Ptr) -> u32)).control_words(crate::ROUNDING_BY_THREAD).goes_by_address(&[0x00d7_2190,0x00d6_f460,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(0x010c_9300, f64::from_bits(0x3e80_0000_0000_0000));

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        let rig = JobRig {
                log,

            };
        builders(e, &rig);
        let owner = e.mem.alloc(0x100);
        for word in 0..0x20 {
            e.mem.set_u32(owner + 0x10 + 4 * word, 0x100 + word);
        }
        let output = e.mem.alloc(0x100);
        e.mem.set_u32(output + 0x20, 0x4000_00ff);
        let contact = e.mem.alloc(0x10);
        e.mem.set_u16(contact, 0x16);
        let other = e.mem.alloc(0x10);
        e.mem.set_u16(other, 0x0b);
        let block = e.mem.alloc(0x80);
        e.mem.set_u32(block, 1);
        e.mem.set_u32(block + 8, 0x1000);
        e.mem.set_u32(block + 0xc, output);
        e.mem.set_u32(block + 0x10, output + 0x80);
        e.mem.set_u32(block + 0x14, 2);
        for (slot, atoms) in [contact, other].into_iter().enumerate() {
            let record = block + 0x18 + 0x1c * slot as u32;
            e.mem.set_u32(record, atoms);
            e.mem.set_u32(record + 4, 0x40 + slot as u32);
            e.mem.set_u32(record + 8, 0x50 + slot as u32);
            e.mem.set_u32(record + 0xc, 0x60 + slot as u32);
            e.mem.set_u32(record + 0x10, 0x70 + slot as u32);
            e.mem.set_u16(record + 0x14, 0x14 + slot as u16);
            e.mem.set_u16(record + 0x18, 1 + slot as u16);
            e.mem.set_u16(record + 0x1a, 3 + slot as u16);
        }
        let job = e.mem.alloc(0x40);
        e.mem.set_u32(job + 0x20, block);
        e.mem.set_u8(job + 0x28, case.word(0) as u8);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }
}
mod hkpcpufirejacobiansetupcallbackjob_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpufirejacobiansetupcallbackjob_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) struct JobRig {}

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records + room);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;

    #[test]
    fn hk_cpu_fire_jacobian_setup_callback_job() {
        Diff::new(entry!(0x00d9_4c40, hkpcpufirejacobiansetupcallbackjob_group::hk_cpu_fire_jacobian_setup_callback_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d0_4e80]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        let _rig = JobRig {

            };
        let owner = e.mem.alloc(0x100);
        let set = e.mem.alloc(0x80);
        let job = e.mem.alloc(0x40);
        e.mem.set_u32(job + 0x18, set);
args![owner, 0x99u32+case.word(0), job].to_vec()
}).run().assert_same();
    }
}
mod hkpcpuintegratemotionjob_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpuintegratemotionjob_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const APPLY_ACCUMULATORS: u32 = 0x00d2_9bf0;

    pub(crate) const APPLY_FORCES_AND_STEP: u32 = 0x00d2_8a30;

    pub(crate) const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;

    pub(crate) struct JobRig {
        pub(crate) log: Log,
    }

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;

    #[test]
    fn hk_cpu_integrate_motion_job() {
        Diff::new(entry!(0x00d9_43d0, hkpcpuintegratemotionjob_group::hk_cpu_integrate_motion_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d2_9bf0,0x00d1_a330,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        let rig = JobRig {
                log,

            };
        log_double(e, &rig.log, APPLY_ACCUMULATORS, 0x66);
        log_double(e, &rig.log, APPLY_FORCES_AND_STEP, 0x77);
        log_double(e, &rig.log, ENTITY_BATCH_RECALC_AABB, 0);
        let state = e.mem.alloc(0x300);
        e.mem.set_u32(state + 0x78, 0x7777);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(owner, state);
        let set = e.mem.alloc(0x60);
        e.mem.set_u32(set + 0x30, 0x4000);
        e.mem.set_u32(set + 0x50, 0x5000);
        let job = e.mem.alloc(0x50);
        e.mem.set_u32(job + 0x18, set);
        e.mem.set_u16(job + 0x34, 3);
        e.mem.set_u16(job + 0x36, 1+case.word(0) as u16);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }
}
mod hkpcpukdtreebuildjob_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpukdtreebuildjob_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const BUILD_TREE: u32 = 0x00d9_d880;

    const SPLIT_TREE_BUILDING: u32 = 0x00df_37b0;

    pub(crate) struct JobRig {
        pub(crate) log: Log,
    }

    fn job_with_words(e: &mut Engine, words: &[(u32, u32)]) -> u32 {
        let job = e.mem.alloc(0x60);
        for (offset, value) in words {
            e.mem.set_u32(job + offset, *value);
        }
        job
    }

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;

    const BUILDER_VECTOR: u32 = 0x0126_84d0;

    const BUILD_TREE_RECURSIVE: u32 = 0x00df_56a0;

    const SPARSE_WRITER_CONSTRUCT: u32 = 0x00df_3110;

    const SPARSE_WRITER_FLUSH: u32 = 0x00df_3160;

    pub(crate) const ADD_JOB_QUEUE_LOCKED: u32 = 0x00d0_4b00;

    pub(crate) const LOCK_QUEUE: u32 = 0x00d0_4400;

    pub(crate) const UNLOCK_QUEUE: u32 = 0x00d0_4420;

    const COPIED: [u32; 12] = [
        0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40,
    ];

    #[test]
    fn hk_cpu_kd_tree_build_fast_distributed_job() {
        Diff::new(entry!(0x00df_7e20, hkpcpukdtreebuildjob_group::hk_cpu_kd_tree_build_fast_distributed_job(u32, Ptr) -> u32)).goes_by_address(&[0x00d0_4e80]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        let rig = JobRig {
                log,

            };
        let sink = rig.log.clone();
        e.register_double(BUILD_TREE, move |e, a| {
            let mut words = a.to_vec();
            words.extend([e.mem.u32(a[0]), e.mem.u32(a[0] + 4)]);
            sink.borrow_mut().push((BUILD_TREE, words));
            e.mem.set_u32(a[6], 0xabc);
            Ret::default()
        });
        log_double(e, &rig.log, SPLIT_TREE_BUILDING, 0);
        let results = e.mem.alloc(0x10);
        let job = job_with_words(
            e,
            &[
                (0x20, 1),
                (0x24, 2),
                (0x28, 3),
                (0x2c, 4),
                (0x30, results),
                (0x38, 7-case.word(0)),
                (0x3c, 5),
                (0x40, 6),
            ],
        );
args![0x99u32, job].to_vec()
}).goes_by_address(&[0x00d9_d880]).run().assert_same();
    }

    #[test]
    fn hk_cpu_kd_tree_build_fast_distributed_sub_job() {
        Diff::new(entry!(0x00df_8440, hkpcpukdtreebuildjob_group::hk_cpu_kd_tree_build_fast_distributed_sub_job(u32, Ptr) -> u32)).goes_by_address(&[0x00df_3110,0x00d0_4e80,0x00df_3160]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        let rig = JobRig {
                log,

            };
        for lane in 0..4 {
            e.mem.set_u32(BUILDER_VECTOR + 4 * lane, 0x100 + lane);
        }
        log_double(e, &rig.log, SPARSE_WRITER_CONSTRUCT, 0);
        log_double(e, &rig.log, SPARSE_WRITER_FLUSH, 0);
        let sink = rig.log.clone();
        e.register_double(BUILD_TREE_RECURSIVE, move |e, a| {
            let mut words = a.to_vec();


            words.extend((0..20).map(|word| e.mem.u32(a[0] + 4 * word)));
            let pair = e.mem.u32(a[0]);
            words.extend([e.mem.u32(pair), e.mem.u32(pair + 4)]);
            words.extend([e.mem.u32(a[1]), e.mem.u32(a[3]), e.mem.u32(a[4])]);
            sink.borrow_mut().push((BUILD_TREE_RECURSIVE, words));
            Ret {
                eax: 40,
                ..Ret::default()
            }
        });
        let out = e.mem.alloc(4);
        let job = e.mem.alloc(0x60);
        for (offset, value) in [
            (0x20, 0x120),
            (0x24, 0x124),
            (0x28, 0x128),
            (0x2c, 0x12c),
            (0x30, 0x130),
            (0x34, 0x134),
            (0x38, 0x138),
            (0x40, 0x140),
            (0x44, 0x144),
            (0x48, 0x148),
            (0x4c, 0x14c),
            (0x50, out),
            (0x54, 0x154),
            (0x58, 0x158+case.word(0)),
        ] {
            e.mem.set_u32(job + offset, value);
        }
args![0x99u32, job].to_vec()
}).goes_by_address(&[0x00df_56a0]).run().assert_same();
    }

    #[test]
    fn hk_cpu_kd_tree_build_coordinator_job() {
        Diff::new(entry!(0x00df_8570, hkpcpukdtreebuildjob_group::hk_cpu_kd_tree_build_coordinator_job(u32, Ptr) -> u32)).goes_by_address(&[0x00d0_4400,0x00d0_4b00,0x00d0_4420,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).goes_by_address(&[0x00e2_aa70])
            .setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        let rig = JobRig {
                log,

            };
        let sink = rig.log.clone();
        e.register_double(ADD_JOB_QUEUE_LOCKED, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..0x1c).map(|word| e.mem.u32(a[2] + 4 * word)));
            sink.borrow_mut().push((ADD_JOB_QUEUE_LOCKED, words));
            Ret::default()
        });
        log_double(e, &rig.log, LOCK_QUEUE, 0x66);
        log_double(e, &rig.log, UNLOCK_QUEUE, 0);
        let flag = e.mem.alloc(4);
        let job = e.mem.alloc(0x60);
        e.mem.set_u32(job + 0x14, flag);
        e.mem.set_u32(job + 0x38, 9);
        e.mem.set_u32(job + 0x50, 0x150);
        for offset in COPIED {
            if offset != 0x14 && offset != 0x38 {
                e.mem.set_u32(job + offset, 0x100 + offset+case.word(0));
            }
        }
args![0x99u32, job].to_vec()
}).run().assert_same();
    }
}
mod hkpcpumoppaabbjob_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpumoppaabbjob_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const QUERY_AABB: u32 = 0x00dd_1da0;

    const ALLOCATOR: u32 = 0x0900_0000;

    pub(crate) struct JobRig {
        pub(crate) log: Log,
    }

    fn job(e: &mut Engine, entries: u32, count: u32) -> u32 {
        let job = e.mem.alloc(0x40);
        for word in 0..4 {
            e.mem.set_u32(job + 0x20 + 4 * word, 1 + word);
        }
        e.mem.set_u32(job + 0x30, 9);
        e.mem.set_u32(job + 0x38, entries);
        e.mem.set_u32(job + 0x3c, count);
        job
    }

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;

    #[test]
    fn hk_cpu_mopp_aabb_query_job() {
        Diff::new(entry!(0x00df_7010, hkpcpumoppaabbjob_group::hk_cpu_mopp_aabb_query_job(u32, Ptr) -> u32)).goes_by_address(&[0x00dd_1da0,0x00c8_5750,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        let rig = JobRig {
                log,

            };
        let allocator = logging_object(e, &rig.log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_double(e, &rig.log, ARRAY_GROW, 0);
        let entries = e.mem.alloc(0x60);
        let buffers = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
        for (index, buffer) in buffers.iter().enumerate() {
            e.mem.set_u32(entries + 0x30 * index as u32 + 0x20, *buffer);
        }

        let sink = rig.log.clone();
        e.register_double(QUERY_AABB, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|word| e.mem.u32(a[1] + 0x10 + 4 * word)));
            words.extend([
                e.mem.u32(a[1] + 0x20),
                e.mem.u32(a[1] + 0x24),
                e.mem.u32(a[1] + 0x28),
            ]);
            words.push(u32::from(e.mem.u8(a[1] + 0x2c)));
            words.extend([e.mem.u32(a[3]), e.mem.u32(a[3] + 4), e.mem.u32(a[3] + 8)]);
            let first = sink.borrow().is_empty();
            sink.borrow_mut().push((QUERY_AABB, words));
            if first {
                let data = e.mem.u32(a[3]);
                e.mem.set_u32(data, 0x77);
                e.mem.set_u32(a[3] + 4, 1);
            }
            Ret::default()
        });
        let job = job(e, entries, 1+case.word(0));
args![0x99u32, job].to_vec()
}).run().assert_same();
    }
}
mod hkpcpushaperaycastjob_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpushaperaycastjob_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) struct JobRig {}

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;

    #[test]
    fn hk_cpu_shape_ray_cast_job() {
        Diff::new(entry!(0x00df_94b0, hkpcpushaperaycastjob_group::hk_cpu_shape_ray_cast_job(u32, Ptr) -> u32)).goes_by_address(&[0x00d0_4e80]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        let _rig = JobRig {

            };
        let job = e.mem.alloc(0x40);
args![0x99u32+case.word(0), job].to_vec()
}).run().assert_same();
    }
}
mod hkpcpusolveconstraintsjobs_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpusolveconstraintsjobs_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) struct JobRig {
        pub(crate) log: Log,
    }

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn owner(e: &mut Engine) -> (u32, u32) {
        let state = e.mem.alloc(0x300);
        e.mem.set_u32(state + 0x2f8, 0xab);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(owner, state);
        (owner, state)
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;

    const SOLVE_CONSTRAINTS_BY_THE_STEPS: u32 = 0x00d8_fb70;

    const EXPORT_IMPULSES_AND_RHS: u32 = 0x00df_0680;

    pub(crate) const ADD_JOB: u32 = 0x00d0_4b50;

    const SOLVE_CONSTRAINTS: u32 = 0x00d8_d030;

    #[test]
    fn zeroes_the_block_only_without_a_selector() {
        Diff::new(entry!(0x00d9_4570, hkpcpusolveconstraintsjobs_group::zeroes_the_block_only_without_a_selector(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d0_4e80, 0x00d8_fb70]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        let rig = JobRig {
                log,

            };
        log_double(e, &rig.log, SOLVE_CONSTRAINTS_BY_THE_STEPS, 0);
        let (owner, _state) = owner(e);
        let data = e.mem.alloc(0x60);
        for word in 0..0x18 {
            e.mem.set_u32(data + 4 * word, 0xdead_beef);
        }
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block + 8, 0x81);
        e.mem.set_u32(block + 0xc, 0x82);
        e.mem.set_u32(block + 0x10, data);

        e.mem.set_u32(block + 0x18, 0x25);
        let job = e.mem.alloc(0x40);
        e.mem.set_u32(job + 0x28, 0x28+case.word(0));
        e.mem.set_u32(job + 0x2c, block);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_cpu_solve_constraints_job() {
        Diff::new(entry!(0x00d9_47e0, hkpcpusolveconstraintsjobs_group::hk_cpu_solve_constraints_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d8_d030,0x00d0_4b50,0x00df_0680,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        monitor(e, 0x200);
        let rig = JobRig {
                log,

            };
        log_double(e, &rig.log, SOLVE_CONSTRAINTS, 0);
        log_double(e, &rig.log, EXPORT_IMPULSES_AND_RHS, 0);
        let sink = rig.log.clone();
        e.register_double(ADD_JOB, move |e, a| {

            let mut words = a.to_vec();
            words.extend((0..16).map(|word| e.mem.u32(a[1] + 4 * word)));
            sink.borrow_mut().push((ADD_JOB, words));
            Ret::default()
        });
        let (owner, _state) = owner(e);
        let area = e.mem.alloc(0x100);
        for word in 0..0x40 {
            e.mem.set_u32(area + 4 * word, 0xdead_beef);
        }
        let set = e.mem.alloc(0x80);
        e.mem.set_u32(set + 0x14, 0x4141);
        e.mem.set_u32(set + 0x30, 0x4343);
        e.mem.set_u32(set + 0x3c, 0x4444);
        e.mem.set_u32(set + 0x40, 0x4545);
        e.mem.set_u16(set + 0x54, 0x5454);
        e.mem.set_u32(set + 0x78, 0x7878);
        let job = e.mem.alloc(0x60);
        e.mem.set_u16(job + 0x10, 0x1010);
        e.mem.set_u32(job + 0x14, 0x1414);
        e.mem.set_u32(job + 0x18, set);
        e.mem.set_u32(job + 0x1c, 0x1c1c);
        e.mem.set_u32(job + 0x20, area);
        e.mem.set_u32(job + 0x28, 0x10);
        e.mem.set_u32(job + 0x2c, 0x20);
        e.mem.set_u32(job + 0x30, 0x40);

        e.mem.set_u32(job + 0x38, 5+case.word(0));
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }
}
mod hkpendofstepcallbackutil_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpendofstepcallbackutil_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ARRAY_SWAP: u32 = 0x00d9_ec10;

    const CALLBACK_FLAGS_OWNER: u32 = 0x00cf_3dd0;

    const ENTRIES_EQUAL: u32 = 0x00d9_e2b0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ALLOCATOR: u32 = 0x0900_0000;

    struct Rig {
        log: Log,

        vtable: u32,
    }

    const VIEW_CALL: u32 = 0x0900_1000;

    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn object(e: &mut Engine, rig: &Rig, hi: u32, lo: u32, flags: u8) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, rig.vtable);
        let block = e.mem.alloc(0x40);
        e.mem.set_u32(object + 0x3c, block);
        for (at, value) in [(0x58, hi), (0x5c, lo)] {
            let part = e.mem.alloc(0xe0);
            e.mem.set_u32(part + 0xd4, value);
            e.mem.set_u32(object + at, part);
        }
        let owner = e.mem.alloc(0x40);
        e.mem.set_u8(owner + 0x26, flags);
        e.mem.set_u32(object + 0x70, owner);
        let group = e.mem.alloc(0x20);
        e.mem.set_u32(object + 0x30, group);
        e.mem.set_u32(object + 0x14, 0x111);
        e.mem.set_u32(object + 0x18, 0x222);
        object
    }

    fn walker(e: &mut Engine, rig: &Rig, entry_flags: &[u8], group_flag: u8) -> (u32, u32, u32) {
        let object = object(e, rig, 0, 0, 0);
        let block = e.mem.alloc(0x100);
        e.mem.set_u16(block + 4, entry_flags.len() as u16);
        e.mem.set_u16(block + 6, 2);
        e.mem.set_u8(block + 0xa, 0x10);
        for (index, flags) in entry_flags.iter().enumerate() {
            e.mem
                .set_u8(block + 0x70 + 0x10 * index as u32 + 0xf, *flags);
        }
        e.mem.set_u32(object + 0x3c, block);
        let group = e.mem.u32(object + 0x30);
        e.mem.set_u8(group + 0x12, group_flag);
        let callback = e.mem.alloc(0x10);
        let callback_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(callback, callback_vtable);
        e.mem.set_u32(callback_vtable, CALLBACK);
        let sink = rig.log.clone();
        e.register_double(CALLBACK, move |e, a| {
            let mut logged = a.to_vec();
            logged.extend((0..13).map(|word| e.mem.u32(a[1] + 4 * word)));
            sink.borrow_mut().push((CALLBACK, logged));
            Ret::default()
        });
        (object, block, callback)
    }

    const CALLBACK: u32 = 0x0900_2000;

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    fn array(e: &mut Engine, words: &[u32], element_words: u32) -> u32 {
        let at = e.mem.alloc(0xc);
        array_at(e, at, words, element_words)
    }

    fn array_at(e: &mut Engine, at: u32, words: &[u32], element_words: u32) -> u32 {
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *word);
        }
        let count = words.len() as u32 / element_words;
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, count);
        e.mem.set_u32(at + 8, count);
        at
    }

    #[test]
    fn calls_back_for_the_flagged_entries() {
        Diff::new(entry!(
            0x00d9_e2e0,
            hkpendofstepcallbackutil_group::calls_back_for_the_flagged_entries(Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let shift: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x100);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR + 0xc, move |e, a| {
                let cell = e.mem.u32(a[1]);
                let block = e.mem.alloc(cell.max(4));
                e.mem.set_u32(a[1], cell >> shift);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(ARRAY_SWAP, move |e, a| {
                sink.borrow_mut().push((ARRAY_SWAP, a.to_vec()));
                for word in 0..3 {
                    let first = e.mem.u32(a[0] + 4 * word);
                    let second = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, second);
                    e.mem.set_u32(a[1] + 4 * word, first);
                }
                Ret::default()
            });
            let sink = log.clone();
            e.register_double(ENTRIES_EQUAL, move |e, a| {
                sink.borrow_mut().push((ENTRIES_EQUAL, a.to_vec()));
                let same =
                    (0..3).all(|word| e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[2] + 4 * word));
                e.mem.set_u8(a[1], u8::from(same));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(VIEW_CALL, move |_, a| {
                sink.borrow_mut().push((VIEW_CALL, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(CALLBACK_FLAGS_OWNER, move |e, a| {
                sink.borrow_mut().push((CALLBACK_FLAGS_OWNER, a.to_vec()));
                Ret {
                    eax: e.mem.u32(a[0] + 0x70),
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x40, VIEW_CALL);
            let rig = Rig { log, vtable };
            let (object, _block, callback) = walker(e, &rig, &[1, case.word(0) as u8, 1], 0);
            args![object, callback, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn drops_the_matching_16_byte_entries() {
        Diff::new(entry!(
            0x00d9_e4a0,
            hkpendofstepcallbackutil_group::drops_the_matching_16_byte_entries(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d9_e2b0, 0x00d9_ec10])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let shift: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x100);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR + 0xc, move |e, a| {
                let cell = e.mem.u32(a[1]);
                let block = e.mem.alloc(cell.max(4));
                e.mem.set_u32(a[1], cell >> shift);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(ARRAY_SWAP, move |e, a| {
                sink.borrow_mut().push((ARRAY_SWAP, a.to_vec()));
                for word in 0..3 {
                    let first = e.mem.u32(a[0] + 4 * word);
                    let second = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, second);
                    e.mem.set_u32(a[1] + 4 * word, first);
                }
                Ret::default()
            });
            let sink = log.clone();
            e.register_double(ENTRIES_EQUAL, move |e, a| {
                sink.borrow_mut().push((ENTRIES_EQUAL, a.to_vec()));
                let same =
                    (0..3).all(|word| e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[2] + 4 * word));
                e.mem.set_u8(a[1], u8::from(same));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(VIEW_CALL, move |_, a| {
                sink.borrow_mut().push((VIEW_CALL, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(CALLBACK_FLAGS_OWNER, move |e, a| {
                sink.borrow_mut().push((CALLBACK_FLAGS_OWNER, a.to_vec()));
                Ret {
                    eax: e.mem.u32(a[0] + 0x70),
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x40, VIEW_CALL);
            let rig = Rig { log, vtable };
            log_double(e, &rig.log, ARRAY_RESERVE, 0);
            let entries = array(e, &[1, 1, 1, 2, 2, 2, 3, 3, 3], 3);
            let items = array(
                e,
                &[
                    2,
                    2,
                    2,
                    90,
                    7,
                    7,
                    7,
                    80,
                    3,
                    3,
                    3,
                    60,
                    9,
                    9,
                    9,
                    50 + case.word(0),
                ],
                4,
            );
            let _old_data = e.mem.u32(items);
            args![entries, items].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn drops_the_matching_12_byte_entries() {
        Diff::new(entry!(
            0x00d9_e680,
            hkpendofstepcallbackutil_group::drops_the_matching_12_byte_entries(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d9_e2b0, 0x00d9_ec10])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let shift: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x100);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR + 0xc, move |e, a| {
                let cell = e.mem.u32(a[1]);
                let block = e.mem.alloc(cell.max(4));
                e.mem.set_u32(a[1], cell >> shift);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(ARRAY_SWAP, move |e, a| {
                sink.borrow_mut().push((ARRAY_SWAP, a.to_vec()));
                for word in 0..3 {
                    let first = e.mem.u32(a[0] + 4 * word);
                    let second = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, second);
                    e.mem.set_u32(a[1] + 4 * word, first);
                }
                Ret::default()
            });
            let sink = log.clone();
            e.register_double(ENTRIES_EQUAL, move |e, a| {
                sink.borrow_mut().push((ENTRIES_EQUAL, a.to_vec()));
                let same =
                    (0..3).all(|word| e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[2] + 4 * word));
                e.mem.set_u8(a[1], u8::from(same));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(VIEW_CALL, move |_, a| {
                sink.borrow_mut().push((VIEW_CALL, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(CALLBACK_FLAGS_OWNER, move |e, a| {
                sink.borrow_mut().push((CALLBACK_FLAGS_OWNER, a.to_vec()));
                Ret {
                    eax: e.mem.u32(a[0] + 0x70),
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x40, VIEW_CALL);
            let _rig = Rig { log, vtable };
            let entries = array(e, &[1, 1, 1, 2, 2, 2], 3);
            let items = array(e, &[2, 2, 2, 5, 5, 5 + case.word(0)], 3);
            let _old_data = e.mem.u32(items);
            args![entries, items].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn merges_by_key() {
        Diff::new(entry!(
            0x00d9_e8b0,
            hkpendofstepcallbackutil_group::merges_by_key(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d9_ec10])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let shift: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x100);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR + 0xc, move |e, a| {
                let cell = e.mem.u32(a[1]);
                let block = e.mem.alloc(cell.max(4));
                e.mem.set_u32(a[1], cell >> shift);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(ARRAY_SWAP, move |e, a| {
                sink.borrow_mut().push((ARRAY_SWAP, a.to_vec()));
                for word in 0..3 {
                    let first = e.mem.u32(a[0] + 4 * word);
                    let second = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, second);
                    e.mem.set_u32(a[1] + 4 * word, first);
                }
                Ret::default()
            });
            let sink = log.clone();
            e.register_double(ENTRIES_EQUAL, move |e, a| {
                sink.borrow_mut().push((ENTRIES_EQUAL, a.to_vec()));
                let same =
                    (0..3).all(|word| e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[2] + 4 * word));
                e.mem.set_u8(a[1], u8::from(same));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(VIEW_CALL, move |_, a| {
                sink.borrow_mut().push((VIEW_CALL, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(CALLBACK_FLAGS_OWNER, move |e, a| {
                sink.borrow_mut().push((CALLBACK_FLAGS_OWNER, a.to_vec()));
                Ret {
                    eax: e.mem.u32(a[0] + 0x70),
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x40, VIEW_CALL);
            let rig = Rig { log, vtable };
            let a1 = object(e, &rig, 1, 5, 0);
            let a2 = object(e, &rig, 3, 0, 0);
            let b1 = object(e, &rig, 1, 2, 0);
            let b2 = object(e, &rig, 1, 5, 0);
            let b3 = object(e, &rig, 4, 0, 0);
            let b4 = object(e, &rig, 0, 9, 0);
            let first = array(e, &[a1, 11, 12, 13, a2, 21, 22, 23], 4);
            let second = array(
                e,
                &[
                    b4,
                    41,
                    42,
                    b1,
                    11,
                    12,
                    b2,
                    21,
                    22,
                    b3,
                    31,
                    32 + case.word(0),
                ],
                3,
            );
            let _old_data = e.mem.u32(second);
            args![first, second].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_end_of_step_callback_util_post_simulation_callback() {
        Diff::new(entry!(
            0x00d9_ea80,
            hkpendofstepcallbackutil_group::hkp_end_of_step_callback_util_post_simulation_callback(
                Ptr, u32
            )
        ))
        .goes_by_address(&[
            0x00d9_e4a0,
            0x00d9_e680,
            0x00c8_5750,
            0x00c9_08c0,
            0x00cf_3dd0,
            0x00d9_e2e0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let shift: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x100);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR + 0xc, move |e, a| {
                let cell = e.mem.u32(a[1]);
                let block = e.mem.alloc(cell.max(4));
                e.mem.set_u32(a[1], cell >> shift);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(ARRAY_SWAP, move |e, a| {
                sink.borrow_mut().push((ARRAY_SWAP, a.to_vec()));
                for word in 0..3 {
                    let first = e.mem.u32(a[0] + 4 * word);
                    let second = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, second);
                    e.mem.set_u32(a[1] + 4 * word, first);
                }
                Ret::default()
            });
            let sink = log.clone();
            e.register_double(ENTRIES_EQUAL, move |e, a| {
                sink.borrow_mut().push((ENTRIES_EQUAL, a.to_vec()));
                let same =
                    (0..3).all(|word| e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[2] + 4 * word));
                e.mem.set_u8(a[1], u8::from(same));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(VIEW_CALL, move |_, a| {
                sink.borrow_mut().push((VIEW_CALL, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(CALLBACK_FLAGS_OWNER, move |e, a| {
                sink.borrow_mut().push((CALLBACK_FLAGS_OWNER, a.to_vec()));
                Ret {
                    eax: e.mem.u32(a[0] + 0x70),
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x40, VIEW_CALL);
            let rig = Rig { log, vtable };
            let callback = e.mem.alloc(0x10);
            let callback_vtable = e.mem.alloc(0x10);
            e.mem.set_u32(callback, callback_vtable);
            e.mem.set_u32(callback_vtable, CALLBACK);
            let sink = rig.log.clone();
            e.register_double(CALLBACK, move |e, a| {
                sink.borrow_mut()
                    .push((CALLBACK, vec![a[0], e.mem.u32(a[1]), e.mem.u32(a[1] + 0xc)]));
                Ret::default()
            });
            let sink = rig.log.clone();
            e.register_double(ARRAY_RESERVE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                let used = e.mem.u32(a[1] + 4) * a[3];
                let block = e.mem.alloc(a[2] * a[3]);
                let old = e.mem.u32(a[1]);
                for word in 0..used / 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(block + 4 * word, value);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let first = object(e, &rig, 1, 1, 4);
            let second = object(e, &rig, 2, 2, 0);
            let third = object(e, &rig, 3, 3, 8);

            let block = e.mem.alloc(0x100);
            e.mem.set_u16(block + 4, 1);
            e.mem.set_u16(block + 6, 0);
            e.mem.set_u8(block + 0xa, 0x10);
            e.mem.set_u8(block + 0x30 + 0xf, 1);
            e.mem.set_u32(first + 0x3c, block);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 4, 5);
            e.mem.set_u8(this + 8, 0);
            array_at(e, this + 0xc, &[first, callback, 0x32], 3);
            array_at(
                e,
                this + 0x18,
                &[
                    second,
                    0x41,
                    0x42 + case.word(0),
                    0xdead,
                    third,
                    0x51,
                    0x52,
                    0xbeef,
                ],
                4,
            );
            array_at(e, this + 0x24, &[second, 0x41, 0x42], 3);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpentityaabbutil_group {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpentityaabbutil_group;
    const ENTITY_MOTION: u32 = 0xf0;

    const ENTITY_SHAPE: u32 = 0x10;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const INPUT_OFFSET_HIGH: u32 = 0x30;

    const INPUT_OFFSET_LOW: u32 = 0x20;

    const INPUT_SCALE: u32 = 0x40;

    const INPUT_TOLERANCE: u32 = 0x08;

    const LOWER_CLAMP: u32 = 0x0126_7e30;

    const MOTION_CENTRE_0: u32 = 0x40;

    const MOTION_CENTRE_1: u32 = 0x50;

    const MOTION_DELTA_ANGLE_W: u32 = 0x9c;

    const MOTION_OBJECT_RADIUS: u32 = 0xa0;

    const ONES: u32 = 0x010e_c7f0;

    const SHAPE_GET_AABB: u32 = 0x1c;

    const UPPER_CLAMP: u32 = 0x011b_6d70;

    const GET_AABB_SINGLE: u32 = 0x0000_a010;

    fn get_aabb_from_shape(e: &mut Engine, a: &[u32]) -> Ret {
        for word in 0..8 {
            let value = e.mem.u32(a[0] + 0x10 + 4 * word);
            e.mem.set_u32(a[3] + 4 * word, value);
        }
        Ret::default()
    }

    fn make_input(e: &mut Engine, low: f32, scale: f32) -> u32 {
        let input = e.mem.alloc(0x50);
        e.mem.set_f32(input + INPUT_TOLERANCE, 2.0);
        set_vec(e, input + INPUT_OFFSET_LOW, [low; 4]);
        set_vec(e, input + INPUT_OFFSET_HIGH, [0.0; 4]);
        set_vec(e, input + INPUT_SCALE, [scale; 4]);
        input
    }

    fn map_constants(e: &mut Engine) {
        for page in [
            0x0101_1000,
            0x0101_6000,
            0x010e_c000,
            0x011b_6000,
            0x0126_7000,
        ] {
            e.map(page, 0x1000);
        }
        e.set_global(HALF_DOUBLE, 0.5f64);
        e.set_global(HALF, 0.5f32);
        for lane in 0..4u32 {
            e.set_global(ONES + 4 * lane, 1.0f32);
            e.set_global(UPPER_CLAMP + 4 * lane, 0x4eff_fc00u32);
            e.set_global(LOWER_CLAMP + 4 * lane, 0u32);
        }
    }

    fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x20);
        for &(slot, target) in slots {
            e.mem.set_u32(vtable + slot, target);
        }
        let this = e.mem.alloc(size);
        e.mem.set_u32(this, vtable);
        this
    }

    fn set_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_entity_aabb_util_entity_batch_recalc_aabb() {
        Diff::new(entry!(
            0x00d1_a330,
            hkpentityaabbutil_group::hkp_entity_aabb_util_entity_batch_recalc_aabb(Ptr, Ptr, i32)
        ))
        .havok_float()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_constants(e);
            e.register(GET_AABB_SINGLE, get_aabb_from_shape);
            let input = make_input(e, 0.0, 67_108_864.0);
            e.mem.set_f32(input + INPUT_TOLERANCE, 0.03);
            let shape = object(e, 0x30, &[(SHAPE_GET_AABB, GET_AABB_SINGLE)]);
            set_vec(e, shape + 0x10, [0.53, 0.61, 0.71, 0.0]);
            set_vec(e, shape + 0x20, [0.89, 0.97, 1.03, 0.0]);
            let entity = e.mem.alloc(0x200);
            e.mem.set_u32(entity + ENTITY_SHAPE, shape);
            let motion = entity + ENTITY_MOTION;
            set_vec(e, motion + MOTION_CENTRE_0, [0.59, 0.83, 0.97, 0.0]);
            set_vec(e, motion + MOTION_CENTRE_1, [0.71, 0.79, 0.83, 0.0]);
            let (count, delta_angle) = match case.word(0) {
                0 => (0i32, 0.37f32),
                1 => (1i32, 0.37f32),
                _ => (1i32, 2.13f32),
            };
            e.mem.set_f32(motion + MOTION_DELTA_ANGLE_W, delta_angle);
            e.mem.set_f32(motion + MOTION_OBJECT_RADIUS, 0.73);
            let entities = e.mem.alloc(4);
            e.mem.set_u32(entities, entity);

            args![input, entities, count].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcylindershape_link {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcylindershape_link;
    use engine_typed::havok::HAVOK;
    const EPSILON: u32 = 0x0104_da4c;

    const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;

    const FOUR_DOUBLE: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const ID_ANGLE_SCALE: u32 = 0x011b_5be4;

    const INDEX_BIAS: u32 = 0x0103_c7c8;

    const INDEX_OFFSET: u32 = 0x011b_5be8;

    const INDEX_SLOPE: u32 = 0x011b_5be0;

    const LANE_MASK: u32 = 0x010c_bfc0;

    const LARGE_DISTANCE: u32 = 0x0104_da48;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONES: u32 = 0x010e_c7f0;

    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;

    const THREE: u32 = 0x0101_7718;

    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;

    const VERTEX_A: u32 = 0x20;

    const VERTEX_B: u32 = 0x30;

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    const CONVEX_RADIUS: u32 = 0x10;

    const CYLINDER_RADIUS: u32 = 0x14;

    const DIRECTION_U: u32 = 0x40;

    const DIRECTION_V: u32 = 0x50;

    const RADIUS_FACTOR: u32 = 0x18;

    fn cylinder(e: &mut Engine, convex_radius: f32, factor: f32) -> Ptr {
        let this = e.mem.alloc(0x60);
        e.mem.set_f32(this + CONVEX_RADIUS, convex_radius);
        e.mem.set_f32(this + CYLINDER_RADIUS, 1.0);
        e.mem.set_f32(this + RADIUS_FACTOR, factor);
        store_vec(e, this + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + VERTEX_B, [0.0, 0.0, 2.0, 0.0]);
        store_vec(e, this + DIRECTION_U, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + DIRECTION_V, [0.0, 1.0, 0.0, 0.0]);
        Ptr::new(this)
    }

    const DEFAULT_RADIUS_FACTOR: u32 = 0x0103_0ff0;

    const SEARCH_LIMIT: u32 = 0x0105_6528;

    const SEARCH_STEP: u32 = 0x0101_6408;

    fn vector_at(e: &mut Engine, v: Vec4) -> Ptr {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        Ptr::new(address)
    }

    #[test]
    fn directions_follow_the_axis() {
        Diff::new(entry!(
            0x00d5_7220,
            hkpcylindershape_link::directions_follow_the_axis(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
            e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
            e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
            e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
            e.set_global(INDEX_OFFSET, -1.0f32);
            e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(FOUR_DOUBLE, 4.0f64);
            e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
            e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem
                    .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
            }

            let this = e.mem.alloc(0x60);
            store_vec(e, this + VERTEX_A, [1.0, 2.0, 3.0, 5.0]);
            store_vec(
                e,
                this + VERTEX_B,
                [1.0, 2.0, 7.0 + case.word(0) as f32, 5.0],
            );
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_cylinder_shape_get_collision_spheres_impl() {
        Diff::new(entry!(0x00d5_7890, hkpcylindershape_link::hkp_cylinder_shape_get_collision_spheres_impl(Ptr, Ptr) -> Ptr)).havok_float().inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(EPSILON, f32::from_bits(0x3400_0000));
        e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
        e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
        e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
        e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
        e.set_global(INDEX_OFFSET, -1.0f32);
        e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
        e.set_global(HALF_DOUBLE, 0.5f64);
        e.set_global(FOUR_DOUBLE, 4.0f64);
        e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
        e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem
                .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
        }

        let this = cylinder(e, 0.13, 0.73 + (case.word(0) & 1) as f32 * 0.31);
        if case.word(0) == 2 {
            store_vec(e, this.addr() + VERTEX_B, [0.0, 0.0, 1.5, 0.0]);
        }
        let out = e.mem.alloc(0x120);

args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_cylinder_shape_constructor() {
        Diff::new(entry!(0x00d5_7aa0, hkpcylindershape_link::hkp_cylinder_shape_constructor(Ptr, u32, u32, f32, f32) -> Ptr)).havok_float().inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(EPSILON, f32::from_bits(0x3400_0000));
        e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
        e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
        e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
        e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
        e.set_global(INDEX_OFFSET, -1.0f32);
        e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
        e.set_global(HALF_DOUBLE, 0.5f64);
        e.set_global(FOUR_DOUBLE, 4.0f64);
        e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
        e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem
                .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
        }

        e.set_global(SEARCH_STEP, f64::from(0.01f32));
        e.set_global(SEARCH_LIMIT, 1.1f32);
        e.set_global(DEFAULT_RADIUS_FACTOR, f32::from_bits(0x3f4c_cccd));
        let this = e.mem.alloc(0x60);
        let end_a = vector_at(e, [0.0, 0.0, 0.0, 9.0]).addr();
        let end_b = vector_at(e, [0.0, 0.0, 2.0, 9.0]).addr();
args![this, end_a, end_b, 0.27f32 + case.word(0) as f32 * 0.37f32, 0.13f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_cylinder_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00d5_7b70,
            hkpcylindershape_link::hkp_cylinder_shape_get_aabb_impl(Ptr, Ptr, f32, Ptr)
        ))
        .havok_float()
        .goes_by_address(&[0x00ed_2808, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00ec_6040])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
            e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
            e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
            e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
            e.set_global(INDEX_OFFSET, -1.0f32);
            e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(FOUR_DOUBLE, 4.0f64);
            e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
            e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem
                    .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
            }

            let this = cylinder(e, 0.13, 1.0);
            let transform = e.mem.alloc(0x40);
            store_vec(e, transform, [0.6, 0.8, 0.0, 0.0]);
            store_vec(e, transform + 0x10, [-0.48, 0.36, 0.8, 0.0]);
            store_vec(e, transform + 0x20, [0.64, -0.48, 0.6, 0.0]);
            store_vec(e, transform + 0x30, [10.13, 20.27, 30.31, 0.0]);
            let out = e.mem.alloc(0x20);
            args![
                this,
                transform,
                0.03f32 + case.word(0) as f32 * 0.29f32,
                out
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcpuagentsectorjob_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpuagentsectorjob_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ADD_TOI_EVENT: u32 = 0x00d0_2e70;

    const COPY_COLLISION_INPUT: u32 = 0x00cf_a7d0;

    const DOUBLE_MAX: u32 = 0x0104_e138;

    const FLOAT_MAX: u32 = 0x0104_da48;

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;

    pub(crate) const LOCK_ISLAND: u32 = 0x00c9_11d0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PROCESS_AGENT: u32 = 0x00cf_edd0;

    pub(crate) const RUN_COMMANDS: u32 = 0x00df_25f0;

    pub(crate) const UNLOCK_ISLAND: u32 = 0x00c9_1210;

    const COUNT: u32 = 0x20;

    const FIND_TOI: u32 = 2;

    const LEAVE_SCRATCH: u32 = 0x10;

    const MOVE_CURSOR: u32 = 1;

    const PEND_ADD: u32 = 4;

    const PEND_REMOVE: u32 = 8;

    fn chunk_world(e: &mut Engine, chunks: &[u32], last_size: u32, last: u32) -> u32 {
        let world = e.mem.alloc(0x80);
        let table = e.mem.alloc(4 * chunks.len() as u32);
        for (slot, chunk) in chunks.iter().enumerate() {
            e.mem.set_u32(table + 4 * slot as u32, *chunk);
        }
        e.mem.set_u32(world + 0x5c, table);
        e.mem.set_u32(world + 0x58, last_size);
        e.mem.set_u32(world + 0x60, last);
        for (offset, value) in [(8, 3), (0xc, 10), (0x10, 20), (0x14, 30)] {
            e.mem.set_u32(world + offset, value);
        }
        world
    }

    fn entry(e: &mut Engine, rig: &Rig, at: u32, class: u8, script: u32) {
        e.mem.set_u32(at + 8, rig.agent);
        e.mem.set_u8(at + 0xc, class);
        e.mem.set_u32(at + 0x10, at + 1);
        e.mem.set_u32(at + 0x14, at + 2);
        e.mem.set_u32(at + 0x1c, script);
    }

    fn job(e: &mut Engine, kind: u8, world: u32, count: u16, index: i16, result: u32) -> u32 {
        let job = e.mem.alloc(0x50);
        e.mem.set_u8(job, kind);
        e.mem.set_u32(job + 0x14, world);
        if result != 0 {
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0xc + 4 * (index as u32), result);
            e.mem.set_u32(job + 0x20, table);
        }
        e.mem.set_u16(job + 0x24, index as u16);
        e.mem.set_u16(job + 0x28, count);
        for word in 0..4 {
            e.mem.set_u32(job + 0x30 + 4 * word, 0x31 + word);
        }
        job
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    fn rig(e: &mut Engine) -> Rig {
        let log = new_log();
        for address in [
            COPY_COLLISION_INPUT,
            ADD_TOI_EVENT,
            LOCK_ISLAND,
            UNLOCK_ISLAND,
            RUN_COMMANDS,
        ] {
            log_double(e, &log, address, 0);
        }
        log_double(e, &log, JOB_DONE, 0x77);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let agent = logging_object(e, &log, AGENT);
        let sink = Rc::clone(&log);
        e.register_double(PROCESS_AGENT, move |e, a| {
            let input = a[1];
            let mut words = a.to_vec();
            words.extend([
                e.mem.u32(input + 0x14),
                e.mem.u32(input + 0x60),
                e.mem.u32(input + 0x50),
            ]);
            sink.borrow_mut().push((PROCESS_AGENT, words));
            let script = e.mem.u32(a[0] + 0x1c);
            let owner = input - 0x140;
            if script & MOVE_CURSOR != 0 {
                e.mem.set_u32(a[2], input + 0xa0);
            }
            if script & FIND_TOI != 0 {
                e.mem.set_f32(input + 0x30b0, 0.5);
            }
            if script & PEND_ADD != 0 {
                e.mem.set_u32(owner + 0x18, 1);
                e.mem.set_u32(owner + 0x1c, 0xc1);
                e.mem.set_u32(owner + 0x20, 0x55);
            }
            if script & PEND_REMOVE != 0 {
                e.mem.set_u32(owner + 0x18, u32::MAX);
                e.mem.set_u32(owner + 0x1c, 0xc2);
            }
            if script & LEAVE_SCRATCH != 0 {
                e.mem.set_u32(input + 0x64, 0x5000);
            }
            if script & COUNT != 0 {
                for (offset, value) in [(8, 5), (0xc, 2), (0x10, 3), (0x14, 4)] {
                    e.mem.set_u32(owner + offset, value);
                }
            }
            Ret::default()
        });
        let dispatcher = e.mem.alloc(0x2000);
        for (offset, value) in [(0x1c30, 0xaa), (0x1c70, 0xbb)] {
            e.mem.set_u32(dispatcher + offset, value);
        }
        let world_toi = e.mem.alloc(0x200);
        let owner = e.mem.alloc(0x200);
        e.mem.set_u32(owner, 0x1234);
        for word in 0..0x14 {
            e.mem.set_u32(owner + 0x90 + 4 * word, 0x100 + word);
        }
        e.mem.set_u32(owner + 0x90, dispatcher);
        e.mem.set_u32(owner + 0x110, world_toi);
        e.set_global(FLOAT_MAX, f32::from_bits(0x7f7f_ffee));
        e.set_global(DOUBLE_MAX, f64::from(f32::from_bits(0x7f7f_ffee)));
        Rig { owner, agent }
    }

    const AGENT: u32 = 0x0900_0000;

    const ALLOCATOR: u32 = 0x0910_0000;

    struct Rig {
        owner: u32,

        agent: u32,
    }

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn hk_cpu_agent_sector_job() {
        Diff::new(entry!(0x00d9_3380, hkpcpuagentsectorjob_scene::hk_cpu_agent_sector_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00cf_a7d0,0x00d9_3310,0x00cf_edd0,0x00d0_2e70,0x00d0_4e80,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let rig = rig(e);
        let (_stream, _records) = monitor(e, 0x100);
        let chunk = e.mem.alloc(0x200);
        entry(
            e,
            &rig,
            chunk,
            0,
            MOVE_CURSOR | FIND_TOI | PEND_ADD | COUNT | LEAVE_SCRATCH,
        );
        entry(e, &rig, chunk + 0x80, 1, PEND_REMOVE);
        let world = chunk_world(e, &[chunk], 0x100, 1);
        let result = e.mem.alloc(0x80);
        e.mem.set_u32(result + 0x10, 8);
        let job = job(e, 0xd, world, 1, 0, result);
args![rig.owner, 0x4444u32+case.word(0), job].to_vec()
}).run().assert_same();
    }
}
mod hkpcpupostcollidejob_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpupostcollidejob_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FREE_RESULTS: u32 = 0x00d9_65b0;

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    fn setup(e: &mut Engine, blocks: &[([u32; 4], u32)]) -> (u32, u32, u32, u32, Log) {
        let log = new_log();
        for address in [LOCK_ISLAND, UNLOCK_ISLAND, RUN_COMMANDS, FREE_RESULTS] {
            log_double(e, &log, address, 0);
        }
        log_double(e, &log, JOB_DONE, 0x55);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(owner, 0x1234);
        let world = e.mem.alloc(0x20);
        for (offset, value) in [(8, 3), (0xc, 10), (0x10, 20), (0x14, 30)] {
            e.mem.set_u32(world + offset, value);
        }
        let table = e.mem.alloc(0xc + 4 * blocks.len() as u32);
        e.mem.set_u32(table, blocks.len() as u32);
        for (slot, (counters, size)) in blocks.iter().enumerate() {
            let block = e.mem.alloc(0x80);
            for (word, counter) in counters.iter().enumerate() {
                e.mem.set_u32(block + 4 * word as u32, *counter);
            }
            e.mem.set_u32(block + 0x10, 8);
            e.mem.set_u32(block + 0x14, *size);
            e.mem.set_u32(table + 0xc + 4 * slot as u32, block);
        }
        let job = e.mem.alloc(0x30);
        e.mem.set_u32(job + 0x14, world);
        e.mem.set_u32(job + 0x20, table);
        (owner, job, world, table, log)
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;

    pub(crate) const LOCK_ISLAND: u32 = 0x00c9_11d0;

    pub(crate) const RUN_COMMANDS: u32 = 0x00df_25f0;

    pub(crate) const UNLOCK_ISLAND: u32 = 0x00c9_1210;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn hk_cpu_post_collide_job() {
        Diff::new(entry!(0x00d9_31a0, hkpcpupostcollidejob_scene::hk_cpu_post_collide_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00c9_11d0,0x00df_25f0,0x00d9_65b0,0x00c9_1210]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).goes_by_address(&[0x00d0_4e80])
            .setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (owner, job, _world, table, _log) =
            setup(e, &[([7, 1, 2, 3], 0x40), ([1, 1, 1, 1], 0)]);
        let (_stream, _records) = monitor(e, 0x100);
        let _first_block = e.mem.u32(table + 0xc);
args![owner, case.word(0), job].to_vec()
}).run().assert_same();
    }
}
mod hkpcpuworldraycastjob_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpuworldraycastjob_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) const ADD_RAY_HIT_HOOK: u32 = 0x0126_ec04;

    #[test]
    fn hkp_fixed_buffer_ray_hit_collector_add_ray_hit() {
        Diff::new(entry!(0x00df_8990, hkpcpuworldraycastjob_scene::hkp_fixed_buffer_ray_hit_collector_add_ray_hit(u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, 0x00e2_b9b0, 0x42);
        e.set_global(ADD_RAY_HIT_HOOK, 0x00e2_b9b0u32);
args![0x1000u32, 0x11u32, 0x22u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkpdefaultworldmaintenancemgr_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpdefaultworldmaintenancemgr_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn manager(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x20);
        e.mem.set_f32(this + 8, 10.0);
        e.mem.set_f32(this + 0xc, 1.0);
        this
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn world(e: &mut Engine, log: &Log, late: f32, islands: &[&[f32]]) -> (u32, u32, u32) {
        let world = e.mem.alloc(0x200);
        let vtable = e.mem.alloc(0x60);
        e.mem.set_u32(vtable + 0x38, 0x0900_0038);
        log_double(e, log, 0x0900_0038, 0);
        let simulation = e.mem.alloc(0x40);
        e.mem.set_u32(simulation, vtable);
        e.mem.set_f32(simulation + 0x14, 1.0);
        e.mem.set_f32(simulation + 0x20, late);
        e.mem.set_u32(world + 8, simulation);
        let list = e.mem.alloc(8 * islands.len() as u32 + 8);
        for (index, entities) in islands.iter().enumerate() {
            let island = e.mem.alloc(0x60);
            let array = e.mem.alloc(8 * entities.len() as u32 + 8);
            for (slot, value) in entities.iter().enumerate() {
                let entity = e.mem.alloc(0x150);
                e.mem.set_f32(entity + 0x13c, *value);
                e.mem.set_u32(array + 4 * slot as u32, entity);
            }
            e.mem.set_u32(island + 0x48, array);
            e.mem.set_u32(island + 0x4c, entities.len() as u32);
            e.mem.set_u32(list + 4 * index as u32, island);
        }
        e.mem.set_u32(world + 0x28, list);
        e.mem.set_u32(world + 0x2c, islands.len() as u32);
        let holder = e.mem.alloc(0x80);
        e.mem.set_u32(world + 0x78, holder);
        (world, simulation, holder)
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    const MINUS_ONE: u32 = 0x0101_2054;

    fn step_info(e: &mut Engine, start: f32, end: f32) -> u32 {
        let step = e.mem.alloc(0x10);
        e.mem.set_f32(step, start);
        e.mem.set_f32(step + 4, end);
        step
    }

    const ISLAND_ROUTINE: u32 = 0x00cc_0ed0;

    #[test]
    fn hkp_default_world_maintenance_mgr_reset_world_time() {
        Diff::new(entry!(
            0x00d0_b3e0,
            hkpdefaultworldmaintenancemgr_scene::hkp_default_world_maintenance_mgr_reset_world_time(
                Ptr, Ptr, Ptr
            )
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00cc_0ed0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(MINUS_ONE, -1.0f32);
            let this = manager(e);
            e.mem.set_f32(this + 8, 10.17);
            let log = new_log();
            let (world, simulation, _holder) = world(e, &log, 3.19, &[&[1.17, 2.31], &[]]);
            e.mem.set_f32(simulation + 0x14, 1.29);
            let _first_island = e.mem.u32(e.mem.u32(world + 0x28));
            let _second_island = e.mem.u32(e.mem.u32(world + 0x28) + 4);
            if case.word(0) == 2 {
                let alt_vtable = e.mem.u32(simulation);
                let alt_sim = e.mem.alloc(0x40);
                e.mem.set_u32(alt_sim, alt_vtable);
                let log_ref = Rc::clone(&log);
                e.register_double(ISLAND_ROUTINE, move |e, a| {
                    log_ref.borrow_mut().push((ISLAND_ROUTINE, a.to_vec()));
                    e.mem.set_u32(world + 8, alt_sim);
                    Ret::default()
                });
            } else {
                log_double(e, &log, ISLAND_ROUTINE, 0);
            }
            let step = step_info(e, 1.37, 2.13 + (case.word(0) & 1) as f32 * 0.67);
            args![this, world, step].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpdefaultworldmemorywatchdog_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpdefaultworldmemorywatchdog_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_ENTITY: u32 = 0x00c9_1620;

    fn install(e: &mut Engine, answers: &[bool]) -> (Removals, Answers) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x24, CHECK_DOUBLE);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, object);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let queue: Answers = Rc::new(RefCell::new(answers.to_vec()));
        let source = Rc::clone(&queue);
        e.register_double(CHECK_DOUBLE, move |_, a| {
            assert_eq!(a.len(), 2);
            let answer = source.borrow_mut().remove(0);
            Ret {
                eax: 0x1200 + u32::from(answer),
                ..Ret::default()
            }
        });
        let removals = Removals::default();
        let sink = Rc::clone(&removals);
        e.register_double(REMOVE_ENTITY, move |e, a| {
            sink.borrow_mut().push((a[0], e.mem.u32(a[1]), a[2]));
            Ret::default()
        });
        (removals, queue)
    }

    fn island(e: &mut Engine, world: u32, priorities: &[i8]) -> (u32, Vec<u32>) {
        let island = e.mem.alloc(0x60);
        e.mem.set_u32(island + 0x18, world);
        let array = e.mem.alloc(4 * priorities.len() as u32 + 4);
        let mut entities = Vec::new();
        for (slot, priority) in priorities.iter().enumerate() {
            let entity = e.mem.alloc(0xe0);
            e.mem.set_u8(entity + 0xd0, *priority as u8);
            e.mem.set_u32(array + 4 * slot as u32, entity);
            entities.push(entity);
        }
        e.mem.set_u32(island + 0x48, array);
        e.mem.set_u32(island + 0x4c, priorities.len() as u32);
        (island, entities)
    }

    type Answers = Rc<RefCell<Vec<bool>>>;

    const CHECK_DOUBLE: u32 = 0x0900_0024;

    type Removals = crate::Observations<(u32, u32, u32)>;

    fn world(e: &mut Engine, active: &[u32], inactive: &[u32]) -> u32 {
        let world = e.mem.alloc(0x60);
        let list = e.mem.alloc(4 * active.len() as u32 + 4);
        for (slot, island) in active.iter().enumerate() {
            e.mem.set_u32(list + 4 * slot as u32, *island);
        }
        e.mem.set_u32(world + 0x28, list);
        e.mem.set_u32(world + 0x2c, active.len() as u32);
        let cold = e.mem.alloc(4 * inactive.len() as u32 + 4);
        for (slot, island) in inactive.iter().enumerate() {
            e.mem.set_u32(cold + 4 * slot as u32, *island);
        }

        e.mem.set_u32(world + 0x34, cold);
        e.mem.set_u32(world + 0x38, inactive.len() as u32);
        world
    }

    #[test]
    fn hkp_default_world_memory_watch_dog_remove_objects_from_island() {
        Diff::new(entry!(0x00e4_8290, hkpdefaultworldmemorywatchdog_scene::hkp_default_world_memory_watch_dog_remove_objects_from_island(Ptr, i32, u32, Ptr))).goes_by_address(&[0x00c9_1620,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (_removals, _answers) = install(e, &[true, false]);
        let (island, _entities) = island(e, 0x5000, &[5, 1, 7]);
        let highest = e.mem.alloc(4);
args![island, 4u32+case.word(0), 0x99u32, highest].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_default_world_memory_watch_dog_free_heap_memory_till_requested_amount_is_available() {
        Diff::new(entry!(0x00e4_8300, hkpdefaultworldmemorywatchdog_scene::hkp_default_world_memory_watch_dog_free_heap_memory_till_requested_amount_is_available(Ptr, Ptr))).goes_by_address(&[0x00e4_8290,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);




        let (_removals, _answers) = install(e, &[false, false, false, false, true]);
        let (active, _) = island(e, 0, &[3]);
        let (inactive, _entities) = island(e, 0, &[5]);
        let populated = world(e, &[active], &[inactive]);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, 0x77-case.word(0));
args![this, populated].to_vec()
}).run().assert_same();
    }
}
mod hkpcylindershape_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcylindershape_sdk;
    const CYLINDER_RADIUS: u32 = 0x14;

    const EPSILON: u32 = 0x0104_da4c;

    const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;

    const FOUR_DOUBLE: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const ID_ANGLE_SCALE: u32 = 0x011b_5be4;

    const INDEX_BIAS: u32 = 0x0103_c7c8;

    const INDEX_OFFSET: u32 = 0x011b_5be8;

    const INDEX_SLOPE: u32 = 0x011b_5be0;

    const LANE_MASK: u32 = 0x010c_bfc0;

    const LARGE_DISTANCE: u32 = 0x0104_da48;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONES: u32 = 0x010e_c7f0;

    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;

    const THREE: u32 = 0x0101_7718;

    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;

    const ZERO: u32 = 0x0101_1d78;

    const CONVEX_RADIUS: u32 = 0x10;

    const DIRECTION_U: u32 = 0x40;

    const DIRECTION_V: u32 = 0x50;

    const RADIUS_FACTOR: u32 = 0x18;

    const VERTEX_A: u32 = 0x20;

    const VERTEX_B: u32 = 0x30;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    fn cylinder(e: &mut Engine, convex_radius: f32, factor: f32) -> Ptr {
        let this = e.mem.alloc(0x60);
        e.mem.set_f32(this + CONVEX_RADIUS, convex_radius);
        e.mem.set_f32(this + CYLINDER_RADIUS, 1.0);
        e.mem.set_f32(this + RADIUS_FACTOR, factor);
        store_vec(e, this + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + VERTEX_B, [0.0, 0.0, 2.0, 0.0]);
        store_vec(e, this + DIRECTION_U, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + DIRECTION_V, [0.0, 1.0, 0.0, 0.0]);
        Ptr::new(this)
    }

    #[test]
    fn hkp_cylinder_shape_convert_vertex_ids_to_vertices_impl() {
        Diff::new(entry!(
            0x00d5_76d0,
            hkpcylindershape_sdk::hkp_cylinder_shape_convert_vertex_ids_to_vertices_impl(
                Ptr, Ptr, i32, Ptr
            )
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00ed_2808, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00ec_6040])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
            e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
            e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
            e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
            e.set_global(INDEX_OFFSET, -1.0f32);
            e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(FOUR_DOUBLE, 4.0f64);
            e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
            e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem
                    .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
            }

            let this = cylinder(e, 0.1, 1.0);
            let ids = e.mem.alloc(8);
            e.mem.set_u16(ids, 0xf1);
            e.mem.set_u16(ids + 2, 0);
            let out = e.mem.alloc(0x20);
            args![this, ids, 1i32 + case.word(0) as i32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcylindershape_service {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcylindershape_service;
    const EPSILON: u32 = 0x0104_da4c;

    const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;

    const FOUR_DOUBLE: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const ID_ANGLE_SCALE: u32 = 0x011b_5be4;

    const INDEX_BIAS: u32 = 0x0103_c7c8;

    const INDEX_OFFSET: u32 = 0x011b_5be8;

    const INDEX_SLOPE: u32 = 0x011b_5be0;

    const LANE_MASK: u32 = 0x010c_bfc0;

    const LARGE_DISTANCE: u32 = 0x0104_da48;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONES: u32 = 0x010e_c7f0;

    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;

    const SEARCH_LIMIT: u32 = 0x0105_6528;

    const SEARCH_STEP: u32 = 0x0101_6408;

    const THREE: u32 = 0x0101_7718;

    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;

    const ZERO: u32 = 0x0101_1d78;

    #[test]
    fn loaded_object_constructor_only_settles_the_constant_when_asked() {
        Diff::new(entry!(0x00d5_7b20, hkpcylindershape_service::loaded_object_constructor_only_settles_the_constant_when_asked(Ptr, u32) -> Ptr)).havok_float().inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(EPSILON, f32::from_bits(0x3400_0000));
        e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
        e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
        e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
        e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
        e.set_global(INDEX_OFFSET, -1.0f32);
        e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
        e.set_global(HALF_DOUBLE, 0.5f64);
        e.set_global(FOUR_DOUBLE, 4.0f64);
        e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
        e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem
                .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
        }

        e.set_global(SEARCH_STEP, f64::from(0.01f32));
        e.set_global(SEARCH_LIMIT, 1.1f32);
        let this = e.mem.alloc(0x60);
args![this, case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkpcpuintegratejob_solver_tasks {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpuintegratejob_solver_tasks;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_CONSTRUCT: u32 = 0x00cb_1830;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_RELEASE: u32 = 0x00a2_9680;

    pub(crate) const FINISH_ADD_AND_GET_NEXT_JOB: u32 = 0x00d0_5020;

    pub(crate) const APPLY_FORCES_AND_STEP: u32 = 0x00d2_8a30;

    pub(crate) const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;

    #[test]
    fn create_build_jacobian_and_solve_jacobian_task_collection() {
        Diff::new(entry!(0x00d9_5130, hkpcpuintegratejob_solver_tasks::create_build_jacobian_and_solve_jacobian_task_collection(Ptr, u32, Ptr, Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).goes_by_address(&[0x00a2_9680])
            .setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let router = e.mem.alloc(0x40);
                let top = e.mem.alloc(0x4000);
                e.mem.set_u32(router, top);
                let heap = e.mem.alloc(8);
                let vt = e.mem.alloc(0x30);
                e.mem.set_u32(heap, vt);
                for offset in [12u32, 16, 24] {
                    e.mem.set_u32(router + offset, heap);
                }
                e.mem.set_u32(vt + 4, 0x0800_0010);
                e.mem.set_u32(vt + 8, 0x0800_0020);
                e.mem.set_u32(vt + 0x10, 0x0800_0020);
                e.register_double(0x0800_0010, |e, a| e.mem.alloc(a[1].max(16)).into_ret());
                e.register_double(0x0800_0020, |_, _| 0u32.into_ret());
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let task = e.mem.alloc(0xc0);
                let world = e.mem.alloc(0x200);
                e.mem.set_u32(task + 0x18, world);
                let entities = e.mem.alloc(8);
                e.mem.set_u32(task + 0x48, entities);
                e.mem.set_u32(task + 0x4c, 1);
                let entity = e.mem.alloc(0x300);
                e.mem.set_u32(entities, entity);
                // One constraint joins the island entity to a fixed body.
                let constraint = e.mem.alloc(0x30);
                e.mem.set_u32(task + 0x1c, 1);
                e.mem.set_u32(entity + 0xac, constraint);
                e.mem.set_u16(entity + 0xb0, 1);
                e.mem.set_u32(constraint + 4, entity);
                e.register_double(0x00cb_1930, |_, a| a[2].into_ret());
                e.register_double(0x00c9_08c0, |e, a| {
                    let data = e.mem.alloc(a[2] * a[3]);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let island = e.mem.alloc(0x100);
                let chunks = e.mem.alloc(0x40);
                let groups = e.mem.alloc(0x40);
                for addr in [
                    MAP_CONSTRUCT,
                    MAP_INSERT,
                    MAP_CLEAR_AND_DEALLOCATE,
                    MAP_RELEASE,
                ] {
                    e.register_double(addr, |_, _| 0u32.into_ret());
                }
                args![task, case.word(0), island, chunks, groups].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00cb_1870,0x00cb_1930,0x00cb_1a90]).goes_by_address(&[0x00cb_1830]).run()
            .assert_same();
    }

    #[test]
    fn integrate_job() {
        Diff::new(entry!(0x00d9_5cf0, hkpcpuintegratejob_solver_tasks::integrate_job(Ptr, u32, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let router = e.mem.alloc(0x40);
                let top = e.mem.alloc(0x4000);
                e.mem.set_u32(router, top);
                let heap = e.mem.alloc(8);
                let vt = e.mem.alloc(0x30);
                e.mem.set_u32(heap, vt);
                for offset in [12u32, 16, 24] {
                    e.mem.set_u32(router + offset, heap);
                }
                e.mem.set_u32(vt + 4, 0x0800_0010);
                e.mem.set_u32(vt + 8, 0x0800_0020);
                e.register_double(0x0800_0010, |e, a| e.mem.alloc(a[1].max(16)).into_ret());
                e.register_double(0x0800_0020, |_, _| 0u32.into_ret());
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let task = e.mem.alloc(0xc0);
                let world = e.mem.alloc(0x200);
                e.mem.set_u32(task + 0x18, world);
                let entities = e.mem.alloc(8);
                e.mem.set_u32(task + 0x48, entities);
                e.mem.set_u32(task + 0x4c, 1);
                let entity = e.mem.alloc(0x300);
                e.mem.set_u32(entities, entity);
                let owner = e.mem.alloc(0x180);
                e.mem.set_u32(owner, world);
                let job = e.mem.alloc(0x60);
                e.mem.set_u32(job + 0x14, task);
                e.register_double(APPLY_FORCES_AND_STEP, |_, _| 7u32.into_ret());
                e.register_double(ENTITY_BATCH_RECALC_AABB, |_, _| 0u32.into_ret());
                e.register_double(FINISH_ADD_AND_GET_NEXT_JOB, |_, _| 3u32.into_ret());
                args![owner, 0x5000u32+case.word(0), job].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00d2_8a30,0x00d1_a330,0x00d0_5020]).run()
            .assert_same();
    }
}
mod hkpdisableentitycollisionfilterclass_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpdisableentitycollisionfilterclass_utility;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn destructor_detaches_the_listener_and_frees_the_entity_array() {
        Diff::new(entry!(0x00e4_6900, hkpdisableentitycollisionfilterclass_utility::destructor_detaches_the_listener_and_frees_the_entity_array(Ptr))).goes_by_address(&[0x00c8_5750,0x00c9_c670]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let fresh = e.mem.alloc(0x10);
        for word in 0..4 {
            e.mem.set_u32(fresh + 4 * word, 0xdddd_dddd);
        }
        let sink = Rc::clone(&log);
        e.register_double(0x0900_0004, move |_, a| {
            sink.borrow_mut().push(vec![4, a[0], a[1]]);
            Ret {
                eax: fresh,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(0x0900_0010, move |_, a| {
            sink.borrow_mut().push(vec![0x10, a[0], a[1], a[2]]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(0x00c9_c670, move |_, a| {
            sink.borrow_mut().push(vec![0x670, a[0], a[1]]);
            Ret::default()
        });
        let this = e.mem.alloc(0x50);
        let bare = e.mem.alloc(0x220);
        let attached = e.mem.alloc(0x220);

        let record = e.mem.alloc(0x10);
        let listeners = e.mem.alloc(8);
        e.mem.set_u32(listeners, 0x4444);
        e.mem.set_u32(listeners + 4, this + 0x30);
        e.mem.set_u32(record + 8, listeners);
        e.mem.set_u16(record + 0xc, 2);
        e.mem.set_u32(attached + 0x214, record);
        let entities = e.mem.alloc(8);
        e.mem.set_u32(entities, bare);
        e.mem.set_u32(entities + 4, attached);
        e.mem.set_u32(this + 0x34, entities);
        e.mem.set_u32(this + 0x38, 1+case.word(0));
        e.mem.set_u32(this + 0x3c, 6);
args![this].to_vec()
}).run().assert_same();
    }
}
mod hkpdisplaybindingdataclass_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpdisplaybindingdataclass_utility;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn pointer_array(e: &mut Engine, array: u32, entries: &[u32], capacity: u32) -> u32 {
        let data = e.mem.alloc(4 * entries.len() as u32 + 4);
        for (slot, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * slot as u32, *entry);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, entries.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        data
    }

    fn watch(e: &mut Engine) -> Events {
        let events = Events::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, tag) in [
            (0x0900_0008, "free object"),
            (0x0900_0010, "free storage"),
            (REMOVE_REFERENCE, "release"),
        ] {
            let sink = Rc::clone(&events);
            e.register_double(address, move |_, a| {
                let words = if address == REMOVE_REFERENCE {
                    a.to_vec()
                } else {
                    a[1..].to_vec()
                };
                sink.borrow_mut().push((tag, words));
                Ret::default()
            });
        }
        events
    }

    type Events = crate::Observations<(&'static str, Vec<u32>)>;

    #[test]
    fn destructor_releases_the_reference_and_the_array() {
        Diff::new(entry!(
            0x00df_f6a0,
            hkpdisplaybindingdataclass_utility::destructor_releases_the_reference_and_the_array(
                Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _events = watch(e);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x14, 0xc0);
            let _data = pointer_array(e, this + 8, &[0xd0, 0, 0xd1 + case.word(0)], 4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_empties_both_arrays_and_keeps_borrowed_storage() {
        Diff::new(entry!(0x00df_f730, hkpdisplaybindingdataclass_utility::destructor_empties_both_arrays_and_keeps_borrowed_storage(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _events = watch(e);
        let this = e.mem.alloc(0x40);
        let _first = pointer_array(e, this + 0x14, &[0xe0+case.word(0)], 2);
        pointer_array(e, this + 8, &[0xf0], 0x8000_0002);
args![this].to_vec()
}).run().assert_same();
    }
}
mod hkpcylindershape_vector {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcylindershape_vector;
    const CONVEX_RADIUS: u32 = 0x10;

    const CYLINDER_RADIUS: u32 = 0x14;

    const DIRECTION_U: u32 = 0x40;

    const DIRECTION_V: u32 = 0x50;

    const EPSILON: u32 = 0x0104_da4c;

    const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;

    const FOUR_DOUBLE: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const ID_ANGLE_SCALE: u32 = 0x011b_5be4;

    const INDEX_BIAS: u32 = 0x0103_c7c8;

    const INDEX_OFFSET: u32 = 0x011b_5be8;

    const INDEX_SLOPE: u32 = 0x011b_5be0;

    const LANE_MASK: u32 = 0x010c_bfc0;

    const LARGE_DISTANCE: u32 = 0x0104_da48;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONES: u32 = 0x010e_c7f0;

    const RADIUS_FACTOR: u32 = 0x18;

    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;

    const THREE: u32 = 0x0101_7718;

    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;

    const VERTEX_A: u32 = 0x20;

    const VERTEX_B: u32 = 0x30;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn angle_pair(low: u32) -> (f32, f32) {
        let step = (low as f64 + 0.5) as f32;
        let first = (step as f64 * f32::from_bits(0x3ebe_8495) as f64) as f32;
        let second = ((1.0 - first as f64 * first as f64) as f32).sqrt();
        (first, second)
    }

    fn cylinder(e: &mut Engine, convex_radius: f32, factor: f32) -> Ptr {
        let this = e.mem.alloc(0x60);
        e.mem.set_f32(this + CONVEX_RADIUS, convex_radius);
        e.mem.set_f32(this + CYLINDER_RADIUS, 1.0);
        e.mem.set_f32(this + RADIUS_FACTOR, factor);
        store_vec(e, this + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + VERTEX_B, [0.0, 0.0, 2.0, 0.0]);
        store_vec(e, this + DIRECTION_U, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + DIRECTION_V, [0.0, 1.0, 0.0, 0.0]);
        Ptr::new(this)
    }

    fn vector_at(e: &mut Engine, v: Vec4) -> Ptr {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        Ptr::new(address)
    }

    #[test]
    fn hkp_cylinder_shape_get_supporting_vertex_impl() {
        Diff::new(entry!(
            0x00d5_7400,
            hkpcylindershape_vector::hkp_cylinder_shape_get_supporting_vertex_impl(Ptr, Ptr, Ptr)
        ))
        .havok_float()
        .goes_by_address(&[0x00ed_2808, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00ec_6040])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
            e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
            e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
            e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
            e.set_global(INDEX_OFFSET, 0.5f32);
            e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(FOUR_DOUBLE, 4.0f64);
            e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
            e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem
                    .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
            }

            let this = cylinder(e, 0.13, 1.0);
            let out = e.mem.alloc(16);
            let (_first, _second) = angle_pair(1);

            let along_x = vector_at(e, [0.73 + case.word(0) as f32 * 0.41, 0.61, 0.29, 0.0]);
            args![this, along_x, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcpuworldgetclosestpointsjob_world_queries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpuworldgetclosestpointsjob_world_queries;
    const COLLECTOR: u32 = 0x18;

    const COLLECT_WITH_LISTENER_A: u32 = 0x00d1_d500;

    const COLLECT_WITH_LISTENER_B: u32 = 0x00d1_b9b0;

    const FLOAT_EPSILON: u32 = 0x0104_da4c;

    const FLOAT_MAX: u32 = 0x0104_da48;

    const HALF: u32 = 0x0101_1588;

    const POINTS: u32 = 0xd0;

    const LISTENER: u32 = 0x0910_0000;

    const OBJECT: u32 = 0x0900_0000;

    fn entry(e: &mut Engine, at: u32, object: u32, words: (u32, u32)) -> u32 {
        let target = e.mem.alloc(0x20);
        e.mem.set_u32(target, object);
        e.mem.set_u32(target + 8, 0xaa);
        e.mem.set_u32(object + 0xc, 0xc0c);
        e.mem.set_u32(at, target);
        e.mem.set_u32(at + 4, words.0);
        e.mem.set_u32(at + 8, words.1);
        e.mem.set_u32(at + 0xc, 0xdead);
        target
    }

    fn group(e: &mut Engine) -> u32 {
        let group = e.mem.alloc(0x80);
        for word in 0..32 {
            e.mem.set_u32(group + 4 * word, 0x100 + word);
        }
        e.mem.set_f32(group + 8, 2.0);
        e.mem.set_u32(group + 0x70, 0x777);
        group
    }

    fn object_with_slot(e: &mut Engine, base: u32, slot: u32) -> u32 {
        let vtable = e.mem.alloc(slot + 4);
        e.mem.set_u32(vtable + slot, base + slot);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn hk_cpu_world_get_closest_points_job() {
        Diff::new(entry!(0x00df_6b50, hkpcpuworldgetclosestpointsjob_world_queries::hk_cpu_world_get_closest_points_job(u32, Ptr) -> u32))

            .control_words(crate::ROUNDING_BY_THREAD)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                e.register_double(0x00d0_4e80, |_, _| 0x55u32.into_ret());
                e.mem.set_u32(FLOAT_MAX, 0x7f7f_ffee);
                e.mem.set_u32(FLOAT_EPSILON, 0x3400_0000);
                e.mem.set_f64(HALF, 0.5);
                let query_object = object_with_slot(e, OBJECT, 0x1c);
                let listener = object_with_slot(e, LISTENER, 0x74);
                for addr in [OBJECT + 0x1c, LISTENER + 0x74, COLLECT_WITH_LISTENER_B] {
                    e.register_double(addr, |_, _| Ret::default());
                }
                e.register_double(COLLECT_WITH_LISTENER_A, |e, a| {
                    e.mem.set_u32(a[1] - POINTS + COLLECTOR + 0x14, 0x9000);
                    Ret::default()
                });
                let group = group(e);
                e.mem.set_f32(group + 8, 1.37);
                let entries = e.mem.alloc(0x20);
                entry(e, entries, query_object, (0x31, 0x32));
                entry(e, entries + 0x10, query_object, (0x41, 0x42));
                let job = e.mem.alloc(0x40);
                e.mem.set_u32(job + 0x18, group);
                e.mem.set_u32(job + 0x20, listener);
                e.mem.set_u32(job + 0x24, 0x2400);
                e.mem.set_u32(job + 0x28, 0x2800);
                e.mem.set_f32(job + 0x2c, 3.19);
                e.mem.set_u32(job + 0x34, entries);
                e.mem.set_u32(job + 0x38, 2);

                args![0x99u32+case.word(0), job].to_vec()
            })
            .goes_by_address(&[0x00d1_d500,0x00d1_b9b0,0x00d0_4e80]).run()
            .assert_same();
    }
}
mod hkpcpuworldlinearcastjob_world_queries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simulation_jobs::hkpcpuworldlinearcastjob_world_queries;
    const CAST_WITH_LISTENER_A: u32 = 0x00d1_cc50;

    const CAST_WITH_LISTENER_B: u32 = 0x00d1_c2b0;

    const CAST_WITH_LISTENER_C: u32 = 0x00df_2750;

    const COLLECTOR: u32 = 0x20;

    const FLOAT_EPSILON: u32 = 0x0104_da4c;

    const FLOAT_MAX: u32 = 0x0104_da48;

    const ONES_VECTOR: u32 = 0x010e_c7f0;

    const SWEEP: u32 = 0x60;

    const SHAPE: u32 = 0x0900_0000;

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    #[test]
    fn hk_cpu_world_linear_cast_job() {
        Diff::new(entry!(0x00df_7340, hkpcpuworldlinearcastjob_world_queries::hk_cpu_world_linear_cast_job(u32, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                e.register_double(0x00d0_4e80, |_, _| 0x55u32.into_ret());
                e.mem.set_u32(FLOAT_MAX, 0x7f7f_ffee);
                e.mem.set_u32(FLOAT_EPSILON, 0x3400_0000);
                e.mem.set_f32(HALF_F32, 0.5);
                for lane in 0..4 {
                    e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
                }
                let shape = e.mem.alloc(16);
                let vt = e.mem.alloc(0x30);
                e.mem.set_u32(shape, vt);
                e.mem.set_u32(vt + 0x1c, SHAPE + 0x1c);
                e.mem.set_u32(shape + 0xc, 0xc0c);
                e.register_double(SHAPE + 0x1c, move |e, a| {
                    for (lane, (low, high)) in
                        [(-1.0f32, 3.0f32), (-2.0, 2.0), (-3.0, 1.0), (0.0, 0.0)]
                            .into_iter()
                            .enumerate()
                    {
                        e.mem.set_f32(a[3] + 4 * lane as u32, low);
                        e.mem.set_f32(a[3] + 0x10 + 4 * lane as u32, high);
                    }
                    Ret::default()
                });
                let group = e.mem.alloc(0x80);
                for word in 0..32 {
                    e.mem.set_u32(group + 4 * word, 0x100 + word);
                }
                e.mem.set_u32(group + 0x70, 0x777);
                let transform = e.mem.alloc(0x40);
                for lane in 0..4 {
                    e.mem.set_f32(transform + 0x30 + 4 * lane, 0.5);
                }
                let body = e.mem.alloc(0x10);
                e.mem.set_u32(body, shape);
                e.mem.set_u32(body + 8, transform);
                let entry = e.mem.alloc(0x30);
                for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(entry + 4 * lane as u32, value);
                }
                e.mem.set_f32(entry + 0x10, 0.25);
                e.mem.set_f32(entry + 0x14, 8.0);
                e.mem.set_u32(entry + 0x20, body);
                e.mem.set_u32(entry + 0x24, 0x2424);
                e.mem.set_u32(entry + 0x28, 0x2828);
                let job = e.mem.alloc(0x40);
                e.mem.set_u32(job + 0x18, group);
                e.mem.set_u32(job + 0x24, entry);
                e.mem.set_u32(job + 0x28, 1);
                for addr in [CAST_WITH_LISTENER_B, CAST_WITH_LISTENER_C] {
                    e.register_double(addr, |_, _| Ret::default());
                }
                e.register_double(CAST_WITH_LISTENER_A, |e, a| {
                    e.mem.set_u32(a[2] - SWEEP + COLLECTOR + 0x14, 0x9999);
                    Ret::default()
                });
                e.mem.set_u32(job + 0x30, 0x3000);
                e.mem.set_u32(job + 0x34, 0x3400);
                e.mem.set_u32(job + 0x38, 0x3800);

                args![0x99u32+case.word(0), job].to_vec()
            })
            .goes_by_address(&[0x00d1_cc50,0x00d1_c2b0,0x00d0_4e80]).goes_by_address(&[0x00df_2750]).run()
            .assert_same();
    }
}
