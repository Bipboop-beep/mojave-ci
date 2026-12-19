//! Differential fixtures for Havok command and memory ops.
use engine as _;
mod hkdefaulterror_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdefaulterror_callback;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const FORMAT_INTO: u32 = 0x00cb_0f60;

    const GET_STACK_TRACE: u32 = 0x00da_2b20;

    const MAP_CLEAR: u32 = 0x00cb_1a60;

    const MAP_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_DESTRUCT: u32 = 0x00a2_9680;

    const MAP_ERASE: u32 = 0x00cb_1fb0;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PRINT_STACK_TRACE: u32 = 0x00da_2990;

    const REMOVE_REFERENCE: u32 = 0x00c9_03b0;

    const STACK_TRACER: u32 = 0x0126_9a84;

    const STACK_TRACER_CREATE: u32 = 0x00da_2bc0;

    const CALLBACK_DOUBLE: u32 = 0x0900_0021;

    const PRINTED_FREE_DOUBLE: u32 = 0x0900_0031;

    fn fill_buffer(e: &mut Engine) {
        e.register(FORMAT_INTO, |e, a| {
            for offset in 0..a[1] {
                e.mem.set_u8(a[0] + offset, b'x');
            }
            Ret::default()
        });
    }

    fn handler(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, 0x00d2_b3b0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 0x20, CALLBACK_DOUBLE);
        e.mem.set_u32(this + 0x24, 0x7777);
        this
    }

    fn record_callback(e: &mut Engine) -> Rc<RefCell<Vec<(u32, u8, u32)>>> {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(CALLBACK_DOUBLE, move |e, a| {
            sink.borrow_mut().push((a[0], e.mem.u8(a[0] + 0x7ff), a[1]));
            Ret::default()
        });
        seen
    }

    #[test]
    fn hk_default_error_message() {
        Diff::new(entry!(0x00d2_b4f0, hkdefaulterror_callback::hk_default_error_message(Ptr, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d2_b3e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let severity=1u32;
let id: u32 = 0x22;
let sections: &[u32] = &[];
let off: &[u32] = &[];


        e.map(0x0126_9000, 0x1000);


        e.map(0x010c_e000, 0x1000);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, PRINTED_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        for address in [
            MAP_GET_WITH_DEFAULT,
            MAP_CLEAR,
            MAP_INSERT,
            MAP_ERASE,
            MAP_RESERVE,
            MAP_DEALLOCATE,
            MAP_DESTRUCT,
            FORMAT_INTO,
            ARRAY_RESERVE_MORE,
            STACK_TRACER_CREATE,
            REMOVE_REFERENCE,
            GET_STACK_TRACE,
            PRINT_STACK_TRACE,
            CALLBACK_DOUBLE,
            PRINTED_FREE_DOUBLE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });


        fill_buffer(e);
        record_callback(e);
        e.set_global(STACK_TRACER, 0x6200u32);
        e.register(GET_STACK_TRACE, |_, _| 4u32.into_ret());
        let off = off.to_vec();
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
            u32::from(off.contains(&a[1])).into_ret()
        });
        let this = handler(e);
        let data = e.mem.alloc(16);
        for (i, section) in sections.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *section);
        }
        e.mem.set_u32(this + 0x14, data);
        e.mem.set_u32(this + 0x18, sections.len() as u32);
args![this, severity, id, 0x33u32+case.word(0), 0x44u32, 0x55u32].to_vec()
}).run().assert_same();
    }
}
mod hkdisplayaabb_collection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayaabb_collection;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn extents_box(e: &mut Engine) -> u32 {
        let this = dirty_box(e);
        for (offset, value) in [(0x60, 1.0f32), (0x64, 2.0), (0x68, 3.0), (0x6c, 9.0)] {
            e.mem.set_f32(this + offset, value);
        }
        for (offset, value) in [(0x70, 10.0f32), (0x74, 20.0), (0x78, 30.0), (0x7c, 9.0)] {
            e.mem.set_f32(this + offset, value);
        }
        this
    }

    fn install_reserve(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let grown = (e.mem.alloc(a[2] * a[3] + 16) + 15) & !15;
            for word in 0..size * 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(grown + 4 * word, value);
            }
            e.mem.set_u32(a[1], grown);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }

    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    #[test]
    fn hk_display_aabb_build_geometry() {
        Diff::new(entry!(
            0x00de_15c0,
            hkdisplayaabb_collection::hk_display_aabb_build_geometry(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            install_reserve(e);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, 0x0900_0044);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x0900_0044, move |e, _| Ret {
                eax: e.mem.alloc(0x18),
                ..Ret::default()
            });

            let this = extents_box(e);
            e.mem.set_f32(this + 0x60, 1.0 + case.word(0) as f32);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .run()
        .assert_same();
    }
}
mod hkdisplaybox_collection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaybox_collection;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    fn extents_box(e: &mut Engine) -> u32 {
        let this = dirty_box(e);
        for (offset, value) in [(0x60, 1.0f32), (0x64, 2.0), (0x68, 3.0), (0x6c, 9.0)] {
            e.mem.set_f32(this + offset, value);
        }
        this
    }

    fn install_reserve(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let grown = (e.mem.alloc(a[2] * a[3] + 16) + 15) & !15;
            for word in 0..size * 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(grown + 4 * word, value);
            }
            e.mem.set_u32(a[1], grown);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    fn install_transform(e: &mut Engine, marker: u32) -> TransformLog {
        let log = TransformLog::default();
        let sink = Rc::clone(&log);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            let vector = words(e, a[2], 4);
            let call = sink.borrow().len() as u32;
            sink.borrow_mut().push((a[0], a[1], a[2], vector.clone()));
            for (i, word) in vector.iter().take(3).enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, *word);
            }
            e.mem.set_u32(a[0] + 12, marker + call);
            Ret::default()
        });
        log
    }

    type TransformLog = Rc<RefCell<Vec<TransformCall>>>;

    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }

    fn words(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(address + 4 * i)).collect()
    }

    type TransformCall = (u32, u32, u32, Vec<u32>);

    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    #[test]
    fn hk_display_box_build_geometry() {
        Diff::new(entry!(
            0x00de_2190,
            hkdisplaybox_collection::hk_display_box_build_geometry(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            install_reserve(e);
            let transforms = install_transform(e, 0x2000);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, 0x0900_0044);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x0900_0044, move |e, _| Ret {
                eax: e.mem.alloc(0x18),
                ..Ret::default()
            });

            let _transforms = transforms;
            let this = extents_box(e);
            e.mem.set_f32(this + 0x64, 2.0 + case.word(0) as f32);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00c7_f640])
        .run()
        .assert_same();
    }
}
mod hkdisplayplane_contact {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayplane_contact;
    use engine_typed::havok::HAVOK;
    fn plane(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0xa0);
        for (offset, v) in [(0x60, A), (0x70, B), (0x80, C), (0x90, D)] {
            store_vec(e, this + offset, v);
        }
        this
    }

    const A: Vec4 = [1.0, 2.0, 3.0, 4.0];

    const B: Vec4 = [10.0, 20.0, 30.0, 40.0];

    const C: Vec4 = [-1.0, 4.0, 2.0, 7.0];

    const D: Vec4 = [2.0, 3.0, 5.0, 6.0];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn hk_display_plane_create_plane_points() {
        Diff::new(entry!(0x00de_4e20, hkdisplayplane_contact::hk_display_plane_create_plane_points(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{




        let this = plane(e); e.mem.set_f32(this+0x70, 1.0+case.word(0) as f32);
        let out = e.mem.alloc(0x40);
args![this, out].to_vec()
}).run().assert_same();
    }
}
mod hkcpujobthreadpool_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkcpujobthreadpool_dispatch;
    const API_GET_CURRENT_THREAD: u32 = 0x00fd_f120;

    const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;

    const API_SET_THREAD_IDEAL_PROCESSOR: u32 = 0x00fd_f12c;

    const API_TLS_GET_VALUE: u32 = 0x00fd_f044;

    const API_TLS_SET_VALUE: u32 = 0x00fd_f04c;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const JOB_QUEUE_PROCESS: u32 = 0x00d0_51b0;

    const MEMORY_INIT_THREAD: u32 = 0x00cb_b930;

    const MEMORY_QUIT_THREAD: u32 = 0x00cb_b990;

    const MEMORY_SYSTEM: u32 = 0x00cb_bfc0;

    const MONITOR_RESET: u32 = 0x00cb_0da0;

    const MONITOR_RESIZE: u32 = 0x00cb_0e50;

    const MONITOR_TLS_INDEX: u32 = 0x0126_835c;

    const ROUTER_CONSTRUCT: u32 = 0x00c8_5770;

    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;

    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;

    const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;

    const SEMAPHORE_RELEASE: u32 = 0x00d0_4390;

    const SET_LOCK_MODE: u32 = 0x00c9_0410;

    const THREAD_CLOSE: u32 = 0x00d8_7920;

    const THREAD_CONSTRUCT: u32 = 0x00d8_7910;

    const THREAD_CREATE: u32 = 0x00d8_7940;

    const THREAD_DESTRUCT: u32 = 0x00d8_7a70;

    const THREAD_NUMBER_TLS_INDEX: u32 = 0x0126_87c8;

    const THREAD_COUNT: u32 = 0x130;

    fn pool_with(e: &mut Engine, count: u32) -> u32 {
        let pool = e.mem.alloc(POOL_BYTES);
        e.mem.set_u32(pool + THREAD_COUNT, count);
        pool
    }

    const POOL_BYTES: u32 = 0x150;

    #[test]
    fn stop_last_thread_signals_waits_and_closes_it() {
        Diff::new(entry!(0x00d2_ce50, hkcpujobthreadpool_dispatch::stop_last_thread_signals_waits_and_closes_it(Ptr) -> u32))

            .goes_by_address(&[0x00d0_4390,0x00d0_4380]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
                e.set_global(MONITOR_TLS_INDEX, 9u32);
                for address in [
                    SEMAPHORE_CONSTRUCT,
                    SEMAPHORE_DESTRUCT,
                    SEMAPHORE_ACQUIRE,
                    SEMAPHORE_RELEASE,
                    THREAD_CONSTRUCT,
                    THREAD_CLOSE,
                    THREAD_CREATE,
                    THREAD_DESTRUCT,
                    SET_LOCK_MODE,
                    JOB_QUEUE_PROCESS,
                    ARRAY_RESERVE_MORE,
                    ROUTER_CONSTRUCT,
                    MEMORY_SYSTEM,
                    MEMORY_INIT_THREAD,
                    MEMORY_QUIT_THREAD,
                    MONITOR_RESIZE,
                    MONITOR_RESET,
                    API_TLS_GET_VALUE,
                    API_TLS_SET_VALUE,
                    API_GET_SYSTEM_INFO,
                    API_GET_CURRENT_THREAD,
                    API_SET_THREAD_IDEAL_PROCESSOR,
                ] {
                    e.register(address, |_, _| Ret::default());
                }

                e.register(THREAD_CLOSE, |_, _| Ret {
                    eax: 0x77,
                    ..Ret::default()
                });
                let pool = pool_with(e, 3-case.word(0));
                let _last = pool + 8 + 0x60;
                args![pool].to_vec()
            })
            .goes_by_address(&[0x00d8_7920])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_cpu_job_thread_pool_wait_for_completion() {
        Diff::new(entry!(
            0x00d2_ce90,
            hkcpujobthreadpool_dispatch::hk_cpu_job_thread_pool_wait_for_completion(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let pool = pool_with(e, 3 - case.word(0));
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdefaulterror_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdefaulterror_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const FORMAT_INTO: u32 = 0x00cb_0f60;

    const GET_STACK_TRACE: u32 = 0x00da_2b20;

    const MAP_CLEAR: u32 = 0x00cb_1a60;

    const MAP_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_DESTRUCT: u32 = 0x00a2_9680;

    const MAP_ERASE: u32 = 0x00cb_1fb0;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PRINT_STACK_TRACE: u32 = 0x00da_2990;

    const REMOVE_REFERENCE: u32 = 0x00c9_03b0;

    const STACK_TRACER_CREATE: u32 = 0x00da_2bc0;

    const CALLBACK_DOUBLE: u32 = 0x0900_0021;

    const PRINTED_FREE_DOUBLE: u32 = 0x0900_0031;

    fn fill_buffer(e: &mut Engine) {
        e.register(FORMAT_INTO, |e, a| {
            for offset in 0..a[1] {
                e.mem.set_u8(a[0] + offset, b'x');
            }
            Ret::default()
        });
    }

    fn handler(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, 0x00d2_b3b0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 0x20, CALLBACK_DOUBLE);
        e.mem.set_u32(this + 0x24, 0x7777);
        this
    }

    fn record_callback(e: &mut Engine) -> Rc<RefCell<Vec<(u32, u8, u32)>>> {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(CALLBACK_DOUBLE, move |e, a| {
            sink.borrow_mut().push((a[0], e.mem.u8(a[0] + 0x7ff), a[1]));
            Ret::default()
        });
        seen
    }

    #[test]
    fn hk_default_error_show_message() {
        Diff::new(entry!(
            0x00d2_b3e0,
            hkdefaulterror_dispatch::hk_default_error_show_message(
                Ptr, u32, u32, u32, u32, u32, u8
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_9000, 0x1000);

            e.map(0x010c_e000, 0x1000);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, PRINTED_FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            for address in [
                MAP_GET_WITH_DEFAULT,
                MAP_CLEAR,
                MAP_INSERT,
                MAP_ERASE,
                MAP_RESERVE,
                MAP_DEALLOCATE,
                MAP_DESTRUCT,
                FORMAT_INTO,
                ARRAY_RESERVE_MORE,
                STACK_TRACER_CREATE,
                REMOVE_REFERENCE,
                GET_STACK_TRACE,
                PRINT_STACK_TRACE,
                CALLBACK_DOUBLE,
                PRINTED_FREE_DOUBLE,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let _ = allocator;
            fill_buffer(e);
            let _seen = record_callback(e);
            let this = handler(e);
            args![
                this,
                0x11u32,
                0u32,
                0x33u32,
                0u32,
                0x55u32 + case.word(0),
                0u32
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00cb_0f60])
        .run()
        .assert_same();
    }
}
mod hkdisplaycone_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaycone_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const FULL_TURN: u32 = 0x0101_ff48;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const QUATERNION_SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0051;

    type AxisCalls = Rc<RefCell<Vec<(Vec4, u32)>>>;

    const FREE_SLOT_DOUBLE: u32 = 0x0900_0052;

    const HALF_F32: u32 = 0x0101_6248;

    const ROTATION_BIAS: u32 = 0x010c_71e0;

    const THREE_F32: u32 = 0x0101_7718;

    const ZERO_F32: u32 = 0x0101_1d78;

    fn cone(e: &mut Engine, direction: Vec4, sides: i32) -> u32 {
        let this = e.mem.alloc(0x90);
        store_vec(e, this + 0x60, APEX);
        store_vec(e, this + 0x70, direction);
        e.mem.set_i32(this + 0x80, sides);
        e.mem.set_f32(this + 0x84, 0.5);
        e.mem.set_f32(this + 0x88, 2.0);
        this
    }

    fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let fresh = e.mem.alloc(capacity * element);
        if size > 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(fresh, &bytes);
        }
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity);
    }

    const APEX: Vec4 = [1.0, 2.0, 3.0, 0.0];

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_display_cone_generate_cone_vertices() {
        Diff::new(entry!(
            0x00de_54b0,
            hkdisplaycone_dispatch::hk_display_cone_generate_cone_vertices(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00cb_2450])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(FULL_TURN, std::f64::consts::TAU);
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(FREE_SLOT_DOUBLE, |_, _| Ret::default());
            e.register_double(ARRAY_RESERVE, |e, a| {
                move_array(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register_double(ARRAY_GROW_BY_ONE, |e, a| {
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                move_array(e, a[1], capacity, a[2]);
                Ret::default()
            });
            let calls: AxisCalls = Rc::new(RefCell::new(Vec::new()));
            let record = Rc::clone(&calls);
            e.register_double(QUATERNION_SET_AXIS_ANGLE, move |e, a| {
                let axis = load_vec(e, a[1]);
                record.borrow_mut().push((axis, a[2]));
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            let _axis_calls = calls;
            let this = cone(e, [0.0, 0.0, 1.0, 0.0], 4 + case.word(0) as i32);
            let out = e.mem.alloc(0x10);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplaysemicircle_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaysemicircle_dispatch;
    use engine_typed::havok::command_and_memory_ops::HkDisplaySemiCircle;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ROTATION_SET_AXIS_ANGLE: u32 = 0x00cb_2e30;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const RESERVE_DOUBLE: u32 = ARRAY_RESERVE;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    fn install_rotation(e: &mut Engine) {
        e.register(ROTATION_DOUBLE, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            Ret::default()
        });
        e.register(ROTATE_DOUBLE, |e, a| {
            let angle = e.mem.f32(a[1]);
            let lane = e.mem.f32(a[2]) + angle;
            e.mem.set_f32(a[0], lane);
            for i in 1..4 {
                let value = e.mem.u32(a[2] + 4 * i);
                e.mem.set_u32(a[0] + 4 * i, value);
            }
            Ret::default()
        });
    }

    fn install_router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register(MEMORY_ROUTER, |e, _| {
            let router = e.mem.u32(0x4800_0000);
            Ret {
                eax: router,
                ..Ret::default()
            }
        });
        e.map(0x4800_0000, 0x1000);
        e.mem.set_u32(0x4800_0000, router);
        e.register(ALLOCATE_DOUBLE, |e, a| Ret {
            eax: aligned(e, a[1]),
            ..Ret::default()
        });
        e.register(FREE_DOUBLE, |_, _| Ret::default());
        allocator
    }

    fn semicircle(e: &mut Engine, start: f32, end: f32, radius: f32, segments: i32) -> u32 {
        let this = aligned(e, 0xa0);
        for (offset, lanes) in [
            (0x60u32, [0.0f32, 0.0, 1.0, 0.0]),
            (0x70, [1.0, 0.0, 0.0, 0.0]),
            (0x80, [10.0, 20.0, 30.0, 1.0]),
        ] {
            for (i, lane) in lanes.into_iter().enumerate() {
                e.mem.set_f32(this + offset + 4 * i as u32, lane);
            }
        }
        e.mem.set_f32(this + 0x90, start);
        e.mem.set_f32(this + 0x94, end);
        e.mem.set_f32(this + 0x98, radius);
        e.mem.set_i32(this + 0x9c, segments);
        this
    }

    const ALLOCATE_DOUBLE: u32 = 0x4800_0004;

    const FREE_DOUBLE: u32 = 0x4800_0010;

    const ROTATE_DOUBLE: u32 = SET_ROTATED_DIR;

    const ROTATION_DOUBLE: u32 = ROTATION_SET_AXIS_ANGLE;

    #[test]
    fn hk_display_semi_circle_generate_points() {
        Diff::new(entry!(
            0x00de_4af0,
            hkdisplaysemicircle_dispatch::hk_display_semi_circle_generate_points(
                Ptr<HkDisplaySemiCircle>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00cb_2e30, 0x00c7_f700, 0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install_router(e);
            install_rotation(e);

            e.register(RESERVE_DOUBLE, |e, a| {
                let data = aligned(e, a[2] * 16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let this = semicircle(e, 0.25, 2.25, 2.0, 4);
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(out + 8, 0x8000_0000 + case.word(0));

            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplayserializeistream_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayserializeistream_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;

    fn install_reader(e: &mut Engine, bytes: &[u8]) -> Stream {
        let stream: Stream = Rc::new(RefCell::new(bytes.iter().copied().collect()));
        let source = Rc::clone(&stream);
        e.register_double(READ_ARRAY_GENERIC, move |e, a| {
            for i in 0..a[2].wrapping_mul(a[3]) {
                let Some(byte) = source.borrow_mut().pop_front() else {
                    break;
                };
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        stream
    }

    type Stream = Rc<RefCell<std::collections::VecDeque<u8>>>;

    fn floats(values: &[f32]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|v| v.to_bits().to_le_bytes())
            .collect()
    }

    const ROTATION_FROM_QUATERNION: u32 = 0x00cb_2d90;

    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    #[test]
    fn hk_display_serialize_i_stream_read_transform() {
        Diff::new(entry!(
            0x00dd_ac80,
            hkdisplayserializeistream_dispatch::hk_display_serialize_i_stream_read_transform(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00dd_8fe0, 0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install_reader(e, &floats(&[5.0, 6.0, 7.0, 0.1, 0.2, 0.3, 0.4]));

            let seen: Seen = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(ROTATION_FROM_QUATERNION, move |e, a| {
                let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                log.borrow_mut().push(words);
                log.borrow_mut().push(vec![a[0]]);
                Ret::default()
            });
            let out = aligned(e, 0x40);
            args![0x1000u32 + 4 * case.word(0), out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkfreelist_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkfreelist_dispatch;
    use engine_typed::havok::HAVOK;

    fn block_of(e: &mut Engine, next: u32, first: u32, count: u32) -> u32 {
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, next);
        e.mem.set_u32(block + 8, first);
        e.mem.set_u32(block + 0xc, count);
        block
    }

    const CALLBACK: u32 = 0x4700_0000;

    #[test]
    fn hk_free_list_walk_memory_block_list() {
        Diff::new(entry!(
            0x00dd_72f0,
            hkfreelist_dispatch::hk_free_list_walk_memory_block_list(Ptr, u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let list = e.mem.alloc(0x34);
            e.mem.set_u32(list + 4, 0x10);
            e.register(CALLBACK, |_, _| Ret::default());
            let second = block_of(e, 0, 0x7000, 1);
            let first = block_of(e, second, 0x6000, 2);

            args![list, first, CALLBACK, 0xaaaau32 + case.word(0), 0xbbbbu32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplayconvex_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayconvex_group;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_display_convex_constructor() {
        Diff::new(entry!(0x00de_1d20, hkdisplayconvex_group::hk_display_convex_constructor(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{




        let this = e.mem.alloc(0xa0);
        for offset in (0..0x60).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
args![this, 0x4455_6677u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkdisplayserializeistream_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayserializeistream_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const AABB_CONSTRUCT: u32 = 0x00de_1190;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const BOX_CONSTRUCT: u32 = 0x00de_1f50;

    const CAPSULE_CONSTRUCT: u32 = 0x00d2_2dc0;

    const CONE_CONSTRUCT: u32 = 0x00de_53b0;

    const CONVEX_CONSTRUCT: u32 = 0x00de_1d20;

    const COPY_TRANSFORM: u32 = 0x00c6_cd60;

    const CYLINDER_CONSTRUCT: u32 = 0x00d5_8510;

    const GEOMETRY_CONSTRUCT: u32 = 0x00cc_e5e0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PLANE_CONSTRUCT: u32 = 0x00de_4f20;

    const READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;

    const ROTATION_FROM_QUATERNION: u32 = 0x00cb_2d90;

    const SEMICIRCLE_CONSTRUCT: u32 = 0x00de_49b0;

    const SPHERE_CONSTRUCT: u32 = 0x00e0_af50;

    fn install_arrays(e: &mut Engine) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE_DOUBLE, |e, a| Ret {
            eax: aligned(e, a[1]),
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, capacity) = (a[1], a[2]);
            let data = aligned(e, capacity * 16);
            let old = e.mem.u32(array);
            for word in 0..e.mem.u32(array + 4) * 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(data + 4 * word, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }

    fn install_constructors(e: &mut Engine, vectors: &'static [usize]) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        e.register(GEOMETRY_CONSTRUCT, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(COPY_TRANSFORM, |_, _| Ret::default());
        e.register(ROTATION_FROM_QUATERNION, |_, _| Ret::default());
        for address in [
            CONVEX_CONSTRUCT,
            BOX_CONSTRUCT,
            AABB_CONSTRUCT,
            CONE_CONSTRUCT,
            SEMICIRCLE_CONSTRUCT,
            PLANE_CONSTRUCT,
            CAPSULE_CONSTRUCT,
            CYLINDER_CONSTRUCT,
            SPHERE_CONSTRUCT,
        ] {
            let log = Rc::clone(&seen);
            e.register_double(address, move |e, a| {
                let mut record = vec![address];
                record.extend_from_slice(a);
                for index in vectors {
                    record.extend((0..4).map(|lane| e.mem.u32(a[*index] + 4 * lane)));
                }
                log.borrow_mut().push(record);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        seen
    }

    fn install_reader(e: &mut Engine, bytes: &[u8]) -> Stream {
        let stream: Stream = Rc::new(RefCell::new(bytes.iter().copied().collect()));
        let source = Rc::clone(&stream);
        e.register_double(READ_ARRAY_GENERIC, move |e, a| {
            for i in 0..a[2].wrapping_mul(a[3]) {
                let Some(byte) = source.borrow_mut().pop_front() else {
                    break;
                };
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        stream
    }

    const ALLOCATE_DOUBLE: u32 = 0x4a00_0004;

    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;

    type Stream = Rc<RefCell<std::collections::VecDeque<u8>>>;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    #[test]
    fn hk_display_serialize_i_stream_read_display_geometry() {
        Diff::new(entry!(
            0x00dd_ada0,
            hkdisplayserializeistream_group::hk_display_serialize_i_stream_read_display_geometry(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00dd_8fe0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let kind = [0u8, 10, 0xff][0];
            let vectors: &'static [usize] = &[];

            install_arrays(e);
            let _seen = install_constructors(e, vectors);

            install_reader(e, &[kind]);
            let out = e.mem.alloc(8);
            e.mem.set_u32(out, 0x1234_5678 + case.word(0));
            args![0x1000u32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkcpujobthreadpool_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkcpujobthreadpool_link;
    const API_GET_CURRENT_THREAD: u32 = 0x00fd_f120;

    const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;

    const API_SET_THREAD_IDEAL_PROCESSOR: u32 = 0x00fd_f12c;

    const API_TLS_GET_VALUE: u32 = 0x00fd_f044;

    const API_TLS_SET_VALUE: u32 = 0x00fd_f04c;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const JOB_QUEUE_PROCESS: u32 = 0x00d0_51b0;

    const MEMORY_INIT_THREAD: u32 = 0x00cb_b930;

    const MEMORY_QUIT_THREAD: u32 = 0x00cb_b990;

    const MEMORY_SYSTEM: u32 = 0x00cb_bfc0;

    const MONITOR_RESET: u32 = 0x00cb_0da0;

    const MONITOR_RESIZE: u32 = 0x00cb_0e50;

    const MONITOR_TLS_INDEX: u32 = 0x0126_835c;

    const ROUTER_CONSTRUCT: u32 = 0x00c8_5770;

    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;

    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;

    const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;

    const SEMAPHORE_RELEASE: u32 = 0x00d0_4390;

    const SET_LOCK_MODE: u32 = 0x00c9_0410;

    const THREAD_CLOSE: u32 = 0x00d8_7920;

    const THREAD_CONSTRUCT: u32 = 0x00d8_7910;

    const THREAD_COUNT: u32 = 0x130;

    const THREAD_CREATE: u32 = 0x00d8_7940;

    const THREAD_DESTRUCT: u32 = 0x00d8_7a70;

    const THREAD_NUMBER_TLS_INDEX: u32 = 0x0126_87c8;

    fn pool_with(e: &mut Engine, count: u32) -> u32 {
        let pool = e.mem.alloc(POOL_BYTES);
        e.mem.set_u32(pool + THREAD_COUNT, count);
        pool
    }

    fn report_processors(e: &mut Engine, processors: u32) {
        e.register_double(API_GET_SYSTEM_INFO, move |e, a| {
            e.mem.set_u32(a[0] + 0x14, processors);
            Ret::default()
        });
    }

    const POOL_BYTES: u32 = 0x150;

    #[test]
    fn hk_cpu_job_thread_pool_set_num_threads() {
        Diff::new(entry!(
            0x00d2_d330,
            hkcpujobthreadpool_link::hk_cpu_job_thread_pool_set_num_threads(Ptr, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            report_processors(e, 4);
            let pool = pool_with(e, 2);
            args![pool, 9u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d2_d240])
        .run()
        .assert_same();
    }
}
mod hkdisplayplane_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayplane_link;
    type Vec4 = [f32; 4];

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install(e: &mut Engine) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(ARRAY_RESERVE, |e, a| {
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let fresh = e.mem.alloc(a[2] * a[3]);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * a[3]);
                e.mem.write(fresh, &bytes);
            }
            e.mem.set_u32(a[1], fresh);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    fn plane(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0xa0);
        for (offset, v) in [(0x60, A), (0x70, B), (0x80, C), (0x90, D)] {
            store_vec(e, this + offset, v);
        }
        this
    }

    const A: Vec4 = [1.0, 2.0, 3.0, 4.0];

    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0041;

    const B: Vec4 = [10.0, 20.0, 30.0, 40.0];

    const C: Vec4 = [-1.0, 4.0, 2.0, 7.0];

    const D: Vec4 = [2.0, 3.0, 5.0, 6.0];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_display_plane_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_5050,
            hkdisplayplane_link::hk_display_plane_get_wireframe_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install(e);
            let this = plane(e);
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(out + 8, 0x8000_0003);
            args![this, out, 0x5555u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00de_4e20])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_display_plane_build_geometry() {
        Diff::new(entry!(
            0x00de_5110,
            hkdisplayplane_link::hk_display_plane_build_geometry(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install(e);
            let this = plane(e);
            e.mem.set_f32(this + 0x80, 1.0 + case.word(0) as f32);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00de_4e20])
        .run()
        .assert_same();
    }
}
mod hkdisplaysphere_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaysphere_link;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ICOSAHEDRON_LARGE: u32 = 0x010e_a648;

    const ICOSAHEDRON_SMALL: u32 = 0x010e_a650;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MINUS_ZERO: u32 = 0x010c_4990;

    const ONE_DOUBLE: u32 = 0x0101_2070;

    const START_DEPTH: u32 = 0x0101_62c0;

    const ALLOCATE_DOUBLE: u32 = 0x0900_0004;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    fn corner_block(e: &mut Engine) -> u32 {
        let block = aligned(e, 0x18);
        let vertices = aligned(e, 0x30);
        let triangles = aligned(e, 0x10);
        for (index, lanes) in [
            [1.0f32, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]
        .into_iter()
        .enumerate()
        {
            for (lane, value) in lanes.into_iter().enumerate() {
                e.mem
                    .set_f32(vertices + 16 * index as u32 + 4 * lane as u32, value);
            }
        }
        for (word, value) in [0u32, 1, 2].into_iter().enumerate() {
            e.mem.set_u32(triangles + 4 * word as u32, value);
        }
        e.mem.set_u32(block, vertices);
        e.mem.set_u32(block + 4, 3);
        e.mem.set_u32(block + 8, 3);
        e.mem.set_u32(block + 0xc, triangles);
        e.mem.set_u32(block + 0x10, 1);
        e.mem.set_u32(block + 0x14, 1);
        block
    }

    #[test]
    fn subdivide_recursive() {
        Diff::new(entry!(
            0x00e0_afe0,
            hkdisplaysphere_link::subdivide_recursive(u32, u32, f32, f32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE_DOUBLE, |e, a| Ret {
                eax: aligned(e, a[1]),
                ..Ret::default()
            });
            e.register(ARRAY_RESERVE, |e, a| {
                let (array, capacity) = (a[1], a[2]);
                let data = aligned(e, capacity * 16);
                let old = e.mem.u32(array);
                for word in 0..e.mem.u32(array + 4) * 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(data + 4 * word, value);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            e.set_global(0x0101_1d78, 0.0f32);
            e.set_global(0x0101_7718, 3.0f32);
            e.set_global(0x0101_6248, 0.5f32);
            e.set_global(MINUS_ZERO, -0.0f32);
            e.set_global(ONE_DOUBLE, 1.0f64);
            e.set_global(START_DEPTH, 2.0f32 + case.word(0) as f32);
            e.set_global(ICOSAHEDRON_SMALL, f64::from_bits(0x3fe0_d2ca_0000_0000));
            e.set_global(ICOSAHEDRON_LARGE, f64::from_bits(0x3feb_3888_0000_0000));

            let block = corner_block(e);
            args![block, 0u32, 2.0f32, 1.0f32].to_vec()
        })
        .goes_by_address(&[0x00e0_afe0])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_display_sphere_build_geometry() {
        Diff::new(entry!(
            0x00e0_b360,
            hkdisplaysphere_link::hk_display_sphere_build_geometry(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00e0_afe0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE_DOUBLE, |e, a| Ret {
                eax: aligned(e, a[1]),
                ..Ret::default()
            });
            e.register(ARRAY_RESERVE, |e, a| {
                let (array, capacity) = (a[1], a[2]);
                let data = aligned(e, capacity * 16);
                let old = e.mem.u32(array);
                for word in 0..e.mem.u32(array + 4) * 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(data + 4 * word, value);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            e.set_global(0x0101_1d78, 0.0f32);
            e.set_global(0x0101_7718, 3.0f32);
            e.set_global(0x0101_6248, 0.5f32);
            e.set_global(MINUS_ZERO, -0.0f32);
            e.set_global(ONE_DOUBLE, 1.0f64);
            e.set_global(START_DEPTH, 2.0f32);
            e.set_global(ICOSAHEDRON_SMALL, f64::from_bits(0x3fe0_d2ca_0000_0000));
            e.set_global(ICOSAHEDRON_LARGE, f64::from_bits(0x3feb_3888_0000_0000));

            let this = aligned(e, 0x80);
            e.mem.set_f32(this + 0x6c, 1.0 + case.word(0) as f32);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkfreelist_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkfreelist_link;

    const CALLBACK: u32 = 0x4700_0000;

    fn block_of(e: &mut Engine, next: u32, first: u32, count: u32) -> u32 {
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, next);
        e.mem.set_u32(block + 8, first);
        e.mem.set_u32(block + 0xc, count);
        block
    }

    fn chain_elements(e: &mut Engine, addresses: &[u32]) -> u32 {
        for pair in addresses.windows(2) {
            e.mem.set_u32(pair[0], pair[1]);
        }
        if let Some(last) = addresses.last() {
            e.mem.set_u32(*last, 0);
        }
        addresses.first().copied().unwrap_or(0)
    }

    fn elements(region: u32, indexes: &[u32]) -> Vec<u32> {
        indexes.iter().map(|i| region + 0x10 * i).collect()
    }

    fn full_allocator(e: &mut Engine) -> u32 {
        e.put_vtable(
            0x4600_0000,
            &[
                0,
                ALLOC_SLOT_4,
                FREE_SLOT_8,
                0,
                SIZE_SLOT_10,
                0,
                ARRAY_ALLOC_18,
                ARRAY_FREE_1C,
            ],
        );
        e.register(ALLOC_SLOT_4, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_SLOT_8, |_, _| Ret::default());
        e.register(SIZE_SLOT_10, |_, a| Ret {
            eax: a[2],
            ..Ret::default()
        });
        e.register(ARRAY_ALLOC_18, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(ARRAY_FREE_1C, |_, _| Ret::default());
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4600_0000);
        allocator
    }

    fn install_sort(e: &mut Engine) {
        e.register(0x00dd_7d00, |e, a| {
            let mut words: Vec<u32> = (a[1]..=a[2]).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            words.sort_unstable();
            for (i, word) in words.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * (a[1] + i as u32), word);
            }
            Ret::default()
        });
    }

    fn list_of(e: &mut Engine, allocator: u32) -> u32 {
        let list = e.mem.alloc(0x34);
        e.mem.set_u32(list + 4, 0x10);
        e.mem.set_u32(list + 0x30, allocator);
        list
    }

    const ALLOC_SLOT_4: u32 = 0x4600_0004;

    const ARRAY_ALLOC_18: u32 = 0x4600_0018;

    const ARRAY_FREE_1C: u32 = 0x4600_001c;

    const FREE_SLOT_8: u32 = 0x4600_0008;

    const SIZE_SLOT_10: u32 = 0x4600_0010;

    #[test]
    fn hk_free_list_walk_memory() {
        Diff::new(entry!(
            0x00dd_78f0,
            hkfreelist_link::hk_free_list_walk_memory(Ptr, u32, u32, u32)
        ))
        .goes_by_address(&[0x00dd_72f0, 0x00dd_7d00])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let allocator = full_allocator(e);
            install_sort(e);
            e.register(CALLBACK, |_, _| Ret::default());
            let region = e.mem.alloc(0x100);
            let list = list_of(e, allocator);

            let spare = block_of(e, 0, 0x7000, 1);
            let block_a = block_of(e, 0, region, 2);
            let block_b = block_of(e, 0, region + 0x40, 2);
            e.mem.set_u32(block_a, block_b);
            let free = chain_elements(e, &elements(region, &[1]));
            e.mem.set_u32(list, free);
            e.mem.set_u32(list + 0xc, block_a);
            e.mem.set_u32(list + 0x10, spare);

            args![list, CALLBACK, 0xaaaau32, 0xbbbbu32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdeepcopier_object_copy {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdeepcopier_object_copy;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FREE_BLOCK: u32 = 0x0900_0010;

    const RESOLVE_CLASS: u32 = 0x0900_0110;

    const SINK_ENTRY: u32 = 0x0900_0210;

    type Maps = Rc<RefCell<std::collections::HashMap<u32, Vec<(u32, u32)>>>>;

    #[derive(Default, Clone)]
    struct Written {
        bytes: u32,
        locals: Vec<[u32; 2]>,
        references: Vec<[u32; 3]>,
    }

    type Script = Rc<RefCell<std::collections::HashMap<u32, Written>>>;

    fn push_record(e: &mut Engine, array: u32, words: &[u32]) {
        let bytes = words.len() as u32 * 4;
        if e.mem.u32(array + 8) & 0x8000_0000 != 0 {
            let data = e.mem.alloc(bytes * 16);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 16);
        }
        let size = e.mem.u32(array + 4);
        let data = e.mem.u32(array);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(data + size * bytes + i as u32 * 4, *word);
        }
        e.mem.set_u32(array + 4, size + 1);
    }

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;

    const COPIER_CONSTRUCT: u32 = 0x00e0_3120;

    const COPIER_COPY_OBJECT: u32 = 0x00e0_4920;

    const COPIER_DESTRUCT: u32 = 0x00e0_3160;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const LAYOUT_CONSTRUCT: u32 = 0x00dc_1680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_FIND_KEY: u32 = 0x00cb_18f0;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const NO_OP_DESTRUCTOR: u32 = 0x00a2_9680;

    const OSTREAM_CONSTRUCT: u32 = 0x00cc_0630;

    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;

    #[test]
    fn hk_deep_copier_deep_copy() {
        Diff::new(
            entry!(0x00e4_afe0, hkdeepcopier_object_copy::hk_deep_copier_deep_copy(Ptr, Ptr, Ptr, Ptr, Ptr, u32) -> Ptr),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let maps: Maps = Rc::default();
                let script: Script = Rc::default();
                let classes_with_vtable: Rc<RefCell<std::collections::HashSet<u32>>> = Rc::default();
                let copier_state: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, FREE_BLOCK);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_BLOCK,
                    COPIER_DESTRUCT,
                    RELOCATION_INFO_DESTRUCT,
                    OSTREAM_DESTRUCT,
                    NO_OP_DESTRUCTOR,
                    MAP_CLEAR_AND_DEALLOCATE,
                ] {
                    e.register_double(address, |_, _| Ret::default());
                }
                e.register_double(ARRAY_GROW, |e, a| {
                    let (array, element) = (a[1], a[2]);
                    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
                    let size = e.mem.u32(array + 4);
                    let new_capacity = (capacity * 2).max(4);
                    let data = e.mem.alloc(new_capacity * element);
                    let old = e.mem.u32(array);
                    for i in 0..size * element {
                        let byte = e.mem.u8(old + i);
                        e.mem.set_u8(data + i, byte);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, new_capacity);
                    Ret::default()
                });
                e.register_double(EASY_ALLOC, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register_double(MEM_COPY, |e, a| {
                    for i in 0..a[2] {
                        let byte = e.mem.u8(a[1] + i);
                        e.mem.set_u8(a[0] + i, byte);
                    }
                    Ret::default()
                });
                e.register_double(MAP_RESERVE, |e, a| {
                    e.mem.set_u32(a[0] + 8, 7);
                    Ret::default()
                });
                let sink = Rc::clone(&maps);
                e.register_double(MAP_INSERT, move |_, a| {
                    let mut maps = sink.borrow_mut();
                    let entries = maps.entry(a[0]).or_default();
                    match entries.iter_mut().find(|(key, _)| *key == a[2]) {
                        Some(entry) => entry.1 = a[3],
                        None => entries.push((a[2], a[3])),
                    }
                    Ret::default()
                });
                let source = Rc::clone(&maps);
                e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                    let maps = source.borrow();
                    let found = maps
                        .get(&a[0])
                        .and_then(|entries| entries.iter().find(|(key, _)| *key == a[1]));
                    Ret {
                        eax: found.map_or(a[2], |entry| entry.1),
                        ..Ret::default()
                    }
                });
                let source = Rc::clone(&maps);
                e.register_double(MAP_FIND_KEY, move |e, a| {
                    let present = source
                        .borrow()
                        .get(&a[0])
                        .is_some_and(|entries| entries.iter().any(|(key, _)| *key == a[1]));
                    Ret {
                        eax: if present { 0 } else { e.mem.u32(a[0] + 8) + 1 },
                        ..Ret::default()
                    }
                });
                e.register_double(LAYOUT_CONSTRUCT, |e, a| {
                    e.mem.set_u32(a[0], a[1]);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register_double(OSTREAM_CONSTRUCT, |e, a| {
                    e.mem.set_u32(a[0] + 8, 0x5eed_0001);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register_double(COPIER_CONSTRUCT, |e, a| {
                    let layout = e.mem.u32(a[1]);
                    e.mem.set_u32(a[0], layout);
                    e.mem.set_u32(a[0] + 4, a[3]);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let classes = Rc::clone(&classes_with_vtable);
                e.register_double(CLASS_HAS_VTABLE, move |e, a| {
                    e.mem
                        .set_u8(a[1], u8::from(classes.borrow().contains(&a[0])));
                    Ret {
                        eax: a[1],
                        ..Ret::default()
                    }
                });
                e.register_double(CLASS_GET_NAME, |_, a| Ret {
                    eax: a[0] + 0x100,
                    ..Ret::default()
                });
                e.register_double(RESOLVE_CLASS, |_, a| Ret {
                    eax: a[1] + 0x200,
                    ..Ret::default()
                });
                e.register_double(SINK_ENTRY, |_, _| Ret::default());
                let scripted = Rc::clone(&script);
                let state = Rc::clone(&copier_state);
                e.register_double(COPIER_COPY_OBJECT, move |e, a| {
                    let (this, object, relocations) = (a[0], a[1], a[5]);
                    state
                        .borrow_mut()
                        .push((e.mem.u32(this), e.mem.u32(this + 4)));
                    let copy = scripted
                        .borrow()
                        .get(&object)
                        .cloned()
                        .expect("scripted object");
                    let buffer = relocations - 0x20;
                    let size = e.mem.u32(buffer + 4);
                    if copy.bytes != 0 && e.mem.u32(buffer + 8) & 0x8000_0000 != 0 {
                        let data = e.mem.alloc(0x100);
                        e.mem.set_u32(buffer, data);
                        e.mem.set_u32(buffer + 8, 0x100);
                    }
                    let data = e.mem.u32(buffer);
                    for i in 0..copy.bytes {
                        e.mem.set_u8(data + size + i, object as u8);
                    }
                    e.mem.set_u32(buffer + 4, size + copy.bytes);
                    for local in &copy.locals {
                        push_record(e, relocations, local);
                    }
                    for reference in &copy.references {
                        push_record(
                            e,
                            relocations + 0xc,
                            &[reference[0], reference[1], reference[2], 0],
                        );
                    }
                    Ret::default()
                });
                script.borrow_mut().insert(
                    0x1011,
                    Written {
                        bytes: 4,
                        ..Written::default()
                    },
                );
                args![0x1011u32, 0x2000u32, 0u32, 0u32, 0u32, 0xa5a5u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00cc_0630,0x00c8_5750,0x00c9_0940,0x00cb_1fe0,0x00e0_3120,0x00d4_70f0,0x00d4_6d40,0x00e0_4920,0x00c8_5690,0x00cb_1260,0x00e0_3160,0x00cb_1a90,0x00e0_28e0,0x00cc_00e0]).goes_by_address(&[0x00dc_1680, 0x00cb_1870, 0x00a2_9680])
            .run()
            .assert_same();
    }
}
mod hkcpujobthreadpool_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkcpujobthreadpool_object;
    const API_GET_CURRENT_THREAD: u32 = 0x00fd_f120;

    const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;

    const API_SET_THREAD_IDEAL_PROCESSOR: u32 = 0x00fd_f12c;

    const API_TLS_GET_VALUE: u32 = 0x00fd_f044;

    const API_TLS_SET_VALUE: u32 = 0x00fd_f04c;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const JOB_QUEUE_PROCESS: u32 = 0x00d0_51b0;

    const MEMORY_INIT_THREAD: u32 = 0x00cb_b930;

    const MEMORY_QUIT_THREAD: u32 = 0x00cb_b990;

    const MEMORY_SYSTEM: u32 = 0x00cb_bfc0;

    const MONITOR_RESET: u32 = 0x00cb_0da0;

    const MONITOR_RESIZE: u32 = 0x00cb_0e50;

    const MONITOR_TLS_INDEX: u32 = 0x0126_835c;

    const ROUTER_CONSTRUCT: u32 = 0x00c8_5770;

    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;

    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;

    const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;

    const SEMAPHORE_RELEASE: u32 = 0x00d0_4390;

    const SET_LOCK_MODE: u32 = 0x00c9_0410;

    const THREAD_CLOSE: u32 = 0x00d8_7920;

    const THREAD_CONSTRUCT: u32 = 0x00d8_7910;

    const THREAD_COUNT: u32 = 0x130;

    const THREAD_CREATE: u32 = 0x00d8_7940;

    const THREAD_DESTRUCT: u32 = 0x00d8_7a70;

    const THREAD_NUMBER_TLS_INDEX: u32 = 0x0126_87c8;

    fn pool_with(e: &mut Engine, count: u32) -> u32 {
        let pool = e.mem.alloc(POOL_BYTES);
        e.mem.set_u32(pool + THREAD_COUNT, count);
        pool
    }

    const POOL_BYTES: u32 = 0x150;

    fn worker_setup(e: &mut Engine) -> (u32, u32, u32, u32) {
        let pool = pool_with(e, 1);
        let r = pool + 8;
        e.mem.set_u32(r, pool + 0x128);
        e.mem.set_u32(r + 0x18, 1);
        e.mem.set_u32(r + 0x1c, 3);
        e.mem.set_u32(pool + 0x128, 0x2222);
        let stream = e.mem.alloc(8);
        e.mem.set_u32(stream, 0x100);
        e.mem.set_u32(stream + 4, 0x180);
        e.register_double(API_TLS_GET_VALUE, move |_, a| Ret {
            eax: if a[0] == 9 { stream } else { 0 },
            ..Ret::default()
        });
        e.register(API_GET_CURRENT_THREAD, |_, _| 0x55u32.into_ret());
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SYSTEM_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x10, SYSTEM_RELEASE_SLOT_DOUBLE);
        let system = e.mem.alloc(8);
        e.mem.set_u32(system, vtable);
        e.register_double(MEMORY_SYSTEM, move |_, _| Ret {
            eax: system,
            ..Ret::default()
        });
        e.register(SYSTEM_SLOT_DOUBLE, |_, _| Ret::default());
        e.register(SYSTEM_RELEASE_SLOT_DOUBLE, |_, _| Ret::default());
        (pool, r, stream, system)
    }

    const SYSTEM_RELEASE_SLOT_DOUBLE: u32 = 0x0900_0013;

    const SYSTEM_SLOT_DOUBLE: u32 = 0x0900_0012;

    #[test]
    fn hk_cpu_job_thread_pool_clear_timer_data() {
        Diff::new(entry!(
            0x00d2_ced0,
            hkcpujobthreadpool_object::hk_cpu_job_thread_pool_clear_timer_data(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let pool = pool_with(e, 2);
            let first = pool + 8;
            let second = pool + 8 + 0x30;
            let third = pool + 8 + 0x60;
            e.mem.set_u32(first + 0x28, 0x10);
            e.mem.set_u32(second + 0x28, 0x20);
            e.mem.set_u32(third + 0x28, 0x30 + case.word(0));
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_worker_thread_func() {
        Diff::new(
            entry!(0x00d2_cfb0, hkcpujobthreadpool_object::hk_worker_thread_func(Ptr) -> u32),
        )
        .goes_by_address(&[0x00c8_5770, 0x00cb_bfc0, 0x00cb_0da0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let (_pool, r, stream, _system) = worker_setup(e);
            e.mem.set_u8(r + 0x21, 1);
            e.register_double(MONITOR_RESET, move |e, _| {
                e.mem.set_u32(stream + 4, 0x200);
                Ret::default()
            });
            e.register_double(JOB_QUEUE_PROCESS, move |e, _| {
                e.mem.set_u8(r + 0x20, 1);
                let current = e.mem.u32(stream + 4);
                e.mem.set_u32(stream + 4, current + 0x10);
                Ret::default()
            });
            args![r].to_vec()
        })
        .goes_by_address(&[0x00cb_b930, 0x00d0_4380, 0x00d0_51b0, 0x00d0_4390, 0x00cb_b990])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_cpu_job_thread_pool_append_timer_data() {
        Diff::new(entry!(
            0x00d2_d2c0,
            hkcpujobthreadpool_object::hk_cpu_job_thread_pool_append_timer_data(Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let pool = pool_with(e, 2);
            e.mem.set_u32(pool + 8 + 0x28, 0x10);
            e.mem.set_u32(pool + 8 + 0x2c, 0x11);
            e.mem.set_u32(pool + 8 + 0x30 + 0x28, 0x20);
            e.mem.set_u32(pool + 8 + 0x30 + 0x2c, 0x21);
            let array = e.mem.alloc(12);
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 0x8000_0004);
            args![pool, array, 0x5000u32 + 4 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplayaabb_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayaabb_object;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const FOURTH_LANE: u32 = 0x0101_1d78;

    fn array_with(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = aligned_block(e, 0x200);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
        array
    }

    fn extents_box(e: &mut Engine) -> u32 {
        let this = dirty_box(e);
        for (offset, value) in [(0x60, 1.0f32), (0x64, 2.0), (0x68, 3.0), (0x6c, 9.0)] {
            e.mem.set_f32(this + offset, value);
        }
        for (offset, value) in [(0x70, 10.0f32), (0x74, 20.0), (0x78, 30.0), (0x7c, 9.0)] {
            e.mem.set_f32(this + offset, value);
        }
        this
    }

    fn install_reserve(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let grown = (e.mem.alloc(a[2] * a[3] + 16) + 15) & !15;
            for word in 0..size * 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(grown + 4 * word, value);
            }
            e.mem.set_u32(a[1], grown);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }

    #[test]
    fn hk_display_aabb_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_1260,
            hkdisplayaabb_object::hk_display_aabb_get_wireframe_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let fourth: u32 = 0x7fc0_0001;

            e.map(0x0101_1000, 0x1000);
            e.mem.set_u32(FOURTH_LANE, fourth);

            install_reserve(e);

            let this = extents_box(e);
            let array = array_with(e, 0x8000_0000);
            args![this, array, 0x5000u32 + 4 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplaybox_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaybox_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const EXTENT_SCALE: u32 = 0x0101_a6b0;

    const FOURTH_LANE: u32 = 0x0101_1d78;

    const NEGATIVE_ZERO: u32 = 0x010c_4990;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    fn array_with(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = aligned_block(e, 0x200);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
        array
    }

    fn extents_box(e: &mut Engine) -> u32 {
        let this = dirty_box(e);
        for (offset, value) in [(0x60, 1.0f32), (0x64, 2.0), (0x68, 3.0), (0x6c, 9.0)] {
            e.mem.set_f32(this + offset, value);
        }
        this
    }

    fn install_reserve(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let grown = (e.mem.alloc(a[2] * a[3] + 16) + 15) & !15;
            for word in 0..size * 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(grown + 4 * word, value);
            }
            e.mem.set_u32(a[1], grown);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    fn install_transform(e: &mut Engine, marker: u32) -> TransformLog {
        let log = TransformLog::default();
        let sink = Rc::clone(&log);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            let vector = words(e, a[2], 4);
            let call = sink.borrow().len() as u32;
            sink.borrow_mut().push((a[0], a[1], a[2], vector.clone()));
            for (i, word) in vector.iter().take(3).enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, *word);
            }
            e.mem.set_u32(a[0] + 12, marker + call);
            Ret::default()
        });
        log
    }

    type TransformLog = Rc<RefCell<Vec<TransformCall>>>;

    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }

    fn words(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(address + 4 * i)).collect()
    }

    type TransformCall = (u32, u32, u32, Vec<u32>);

    #[test]
    fn hk_display_box_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_2050,
            hkdisplaybox_object::hk_display_box_get_wireframe_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_08c0, 0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let fourth: u32 = 0;

            e.map(0x0101_1000, 0x1000);
            e.map(0x0101_a000, 0x1000);
            e.map(0x010c_4000, 0x1000);
            e.mem.set_u32(FOURTH_LANE, fourth);
            e.set_global(EXTENT_SCALE, -1.0f64);
            e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);

            install_reserve(e);
            let _transforms = install_transform(e, 0x1000);

            let this = extents_box(e);
            let array = array_with(e, 0x8000_0000);
            args![this, array, 0x5000u32 + 4 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplaysphere_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaysphere_object;
    const ROTATION_FROM_QUATERNION: u32 = 0x00cb_2d90;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    #[test]
    fn hk_display_sphere_constructor() {
        Diff::new(entry!(0x00e0_af50, hkdisplaysphere_object::hk_display_sphere_constructor(Ptr, Ptr, u32, u32) -> Ptr))

            .goes_by_address(&[0x00cb_2d90]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.register(ROTATION_FROM_QUATERNION, |_, _| Ret::default());

                let this = aligned(e, 0x80);
                e.mem.write(this, &[0xcd; 0x80]);
                let vector = aligned(e, 0x10);
                for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(vector + 4 * lane as u32, value);
                }
                args![this, vector, 7u32+case.word(0), 9u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkcommandrouter_packfile_records {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkcommandrouter_packfile_records;
    #[test]
    fn hk_command_router_consume_commands() {
        Diff::new(entry!(
            0x00dd_9660,
            hkcommandrouter_packfile_records::hk_command_router_consume_commands(Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let router = e.mem.alloc(32);
            let output = e.mem.alloc(16);
            let archive = e.mem.alloc(16);
            e.register_double(0x00dd_90e0, |e, a| {
                e.mem.set_u8(a[1], 1);
                a[1].into_ret()
            });
            e.register_double(0x00dd_8fe0, |e, a| {
                e.mem.set_u8(a[1], 0xf0);
                0u32.into_ret()
            });
            args![router, output, archive].to_vec()
        })
        .goes_by_address(&[0x00dd_8fe0, 0x00dd_90e0])
        .run()
        .assert_same();
    }
}
mod hkcpujobthreadpool_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkcpujobthreadpool_query;
    const API_GET_CURRENT_THREAD: u32 = 0x00fd_f120;

    const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;

    const API_SET_THREAD_IDEAL_PROCESSOR: u32 = 0x00fd_f12c;

    const API_TLS_GET_VALUE: u32 = 0x00fd_f044;

    const API_TLS_SET_VALUE: u32 = 0x00fd_f04c;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const JOB_QUEUE_PROCESS: u32 = 0x00d0_51b0;

    const MEMORY_INIT_THREAD: u32 = 0x00cb_b930;

    const MEMORY_QUIT_THREAD: u32 = 0x00cb_b990;

    const MEMORY_SYSTEM: u32 = 0x00cb_bfc0;

    const MONITOR_RESET: u32 = 0x00cb_0da0;

    const MONITOR_RESIZE: u32 = 0x00cb_0e50;

    const MONITOR_TLS_INDEX: u32 = 0x0126_835c;

    const ROUTER_CONSTRUCT: u32 = 0x00c8_5770;

    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;

    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;

    const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;

    const SEMAPHORE_RELEASE: u32 = 0x00d0_4390;

    const SET_LOCK_MODE: u32 = 0x00c9_0410;

    const THREAD_CLOSE: u32 = 0x00d8_7920;

    const THREAD_CONSTRUCT: u32 = 0x00d8_7910;

    const THREAD_COUNT: u32 = 0x130;

    const THREAD_CREATE: u32 = 0x00d8_7940;

    const THREAD_DESTRUCT: u32 = 0x00d8_7a70;

    const THREAD_NUMBER_TLS_INDEX: u32 = 0x0126_87c8;

    fn pool_with(e: &mut Engine, count: u32) -> u32 {
        let pool = e.mem.alloc(POOL_BYTES);
        e.mem.set_u32(pool + THREAD_COUNT, count);
        pool
    }

    fn report_processors(e: &mut Engine, processors: u32) {
        e.register_double(API_GET_SYSTEM_INFO, move |e, a| {
            e.mem.set_u32(a[0] + 0x14, processors);
            Ret::default()
        });
    }

    const POOL_BYTES: u32 = 0x150;

    #[test]
    fn add_thread_sets_up_the_next_record_and_raises_the_count() {
        Diff::new(entry!(0x00d2_d240, hkcpujobthreadpool_query::add_thread_sets_up_the_next_record_and_raises_the_count(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let (processors, _ideal) = [(3u32, 0u32), (2, 1)][0];

        e.map(0x0126_8000, 0x1000);
        e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
        e.set_global(MONITOR_TLS_INDEX, 9u32);
        for address in [
            SEMAPHORE_CONSTRUCT,
            SEMAPHORE_DESTRUCT,
            SEMAPHORE_ACQUIRE,
            SEMAPHORE_RELEASE,
            THREAD_CONSTRUCT,
            THREAD_CLOSE,
            THREAD_CREATE,
            THREAD_DESTRUCT,
            SET_LOCK_MODE,
            JOB_QUEUE_PROCESS,
            ARRAY_RESERVE_MORE,
            ROUTER_CONSTRUCT,
            MEMORY_SYSTEM,
            MEMORY_INIT_THREAD,
            MEMORY_QUIT_THREAD,
            MONITOR_RESIZE,
            MONITOR_RESET,
            API_TLS_GET_VALUE,
            API_TLS_SET_VALUE,
            API_GET_SYSTEM_INFO,
            API_GET_CURRENT_THREAD,
            API_SET_THREAD_IDEAL_PROCESSOR,
        ] {
            e.register(address, |_, _| Ret::default());
        }


            report_processors(e, processors);
            e.register(THREAD_CREATE, |_, _| 1u32.into_ret());
            let pool = pool_with(e, 2);
            e.mem.set_u32(pool + 0x140, 0x4444);
            e.mem.set_u32(pool + 0x144, 0x2222);
            let r = pool + 8 + 0x60;
            e.mem.set_u8(r + 0x20, 9);
            e.mem.set_u8(r + 0x21, 9);
            e.mem.set_u32(r + 0x28, 5);
            e.mem.set_u32(r + 0x2c, 5+case.word(0));
args![pool].to_vec()
}).run().assert_same();
    }
}
mod hkdisplayaabb_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayaabb_sdk;
    use engine_typed::havok::HAVOK;
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }

    #[test]
    fn hk_display_aabb_set_extents() {
        Diff::new(entry!(
            0x00de_1170,
            hkdisplayaabb_sdk::hk_display_aabb_set_extents(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = dirty_box(e);
            let minimum = aligned_block(e, 16);
            let maximum = aligned_block(e, 16);
            for i in 0..4 {
                e.mem.set_u32(minimum + 4 * i, 0x10 + i);
                e.mem.set_u32(maximum + 4 * i, 0x20 + i + case.word(0));
            }
            args![this, minimum, maximum].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn construct_with_extents_copies_them_word_by_word() {
        Diff::new(entry!(0x00de_1190, hkdisplayaabb_sdk::construct_with_extents_copies_them_word_by_word(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let this = dirty_box(e);

        let source = e.mem.alloc(0x20) + 4;
        for i in 0..8 {
            e.mem.set_u32(source + 4 * i, 0x100 + i+case.word(0));
        }
args![this, source, source + 16].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_display_aabb_construct() {
        Diff::new(entry!(0x00de_1210, hkdisplayaabb_sdk::hk_display_aabb_construct(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let this = dirty_box(e);
                e.mem.set_f32(this + 0x60, 1.0 + case.word(0) as f32);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkdisplaybox_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaybox_sdk;
    use engine_typed::havok::HAVOK;
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }

    #[test]
    fn hk_display_box_construct() {
        Diff::new(entry!(0x00de_1f50, hkdisplaybox_sdk::hk_display_box_construct(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let this = dirty_box(e);
                let source = aligned_block(e, 16);
                for i in 0..4 {
                    e.mem.set_u32(source + 4 * i, 0x100 + i + case.word(0));
                }
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_display_box_construct_ov2() {
        Diff::new(entry!(0x00de_1fc0, hkdisplaybox_sdk::hk_display_box_construct_ov2(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let this = dirty_box(e);
                e.mem.set_f32(this + 0x70, 1.0 + case.word(0) as f32);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn set_half_extents_and_transform_copies_the_five_vectors() {
        Diff::new(entry!(
            0x00de_2010,
            hkdisplaybox_sdk::set_half_extents_and_transform_copies_the_five_vectors(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = dirty_box(e);
            let extents = aligned_block(e, 16);
            let transform = aligned_block(e, 0x40);
            for i in 0..4 {
                e.mem.set_u32(extents + 4 * i, 0x10 + i + case.word(0));
            }
            for i in 0..16 {
                e.mem.set_u32(transform + 4 * i, 0x100 + i);
            }
            args![this, extents, transform].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplaycapsule_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaycapsule_sdk;
    use engine_typed::havok::HAVOK;
    fn dirty_capsule(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x90);
        for offset in (0..0x90).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }

    fn endpoints(e: &mut Engine) -> (u32, u32) {
        let start = aligned_block(e, 16);
        let end = aligned_block(e, 16);
        for i in 0..4 {
            e.mem.set_f32(start + 4 * i, 1.0 + i as f32);
            e.mem.set_f32(end + 4 * i, 5.0 + i as f32);
        }
        (start, end)
    }

    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    #[test]
    fn hk_display_capsule_construct() {
        Diff::new(entry!(0x00d2_2dc0, hkdisplaycapsule_sdk::hk_display_capsule_construct(Ptr, Ptr, Ptr, f32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let this = dirty_capsule(e);
        let (start, end) = endpoints(e);
args![this, start, end, 0.5f32+case.word(0) as f32, 0x1111u32, 0x2222u32].to_vec()
}).run().assert_same();
    }
}
mod hkfreelist_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkfreelist_sdk;
    use engine_typed::havok::HAVOK;
    fn block_of(e: &mut Engine, next: u32, first: u32, count: u32) -> u32 {
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, next);
        e.mem.set_u32(block + 8, first);
        e.mem.set_u32(block + 0xc, count);
        block
    }

    fn full_allocator(e: &mut Engine) -> u32 {
        e.put_vtable(
            0x4600_0000,
            &[
                0,
                ALLOC_SLOT_4,
                FREE_SLOT_8,
                0,
                SIZE_SLOT_10,
                0,
                ARRAY_ALLOC_18,
                ARRAY_FREE_1C,
            ],
        );
        e.register(ALLOC_SLOT_4, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_SLOT_8, |_, _| Ret::default());
        e.register(SIZE_SLOT_10, |_, a| Ret {
            eax: a[2],
            ..Ret::default()
        });
        e.register(ARRAY_ALLOC_18, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(ARRAY_FREE_1C, |_, _| Ret::default());
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4600_0000);
        allocator
    }

    fn install_sort(e: &mut Engine) {
        e.register(0x00dd_7d00, |e, a| {
            let mut words: Vec<u32> = (a[1]..=a[2]).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            words.sort_unstable();
            for (i, word) in words.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * (a[1] + i as u32), word);
            }
            Ret::default()
        });
    }

    fn list_of(e: &mut Engine, allocator: u32) -> u32 {
        let list = e.mem.alloc(0x34);
        e.mem.set_u32(list + 4, 0x10);
        e.mem.set_u32(list + 0x30, allocator);
        list
    }

    const ALLOC_SLOT_4: u32 = 0x4600_0004;

    const ARRAY_ALLOC_18: u32 = 0x4600_0018;

    const ARRAY_FREE_1C: u32 = 0x4600_001c;

    const FREE_SLOT_8: u32 = 0x4600_0008;

    const SIZE_SLOT_10: u32 = 0x4600_0010;

    #[test]
    fn hk_free_list_get_blocks() {
        Diff::new(entry!(
            0x00dd_7480,
            hkfreelist_sdk::hk_free_list_get_blocks(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let list = e.mem.alloc(0x34);
            let used_second = block_of(e, 0, 0, 0);
            let used_first = block_of(e, used_second, 0, 0);
            let spare = block_of(e, 0, 0, 0);
            e.mem.set_u32(list + 0xc, used_first);
            e.mem.set_u32(list + 0x10, spare);
            let out = e.mem.alloc(0x10);
            args![list, out, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_find_garbage() {
        Diff::new(entry!(0x00dd_7680, hkfreelist_sdk::hk_free_list_find_garbage(Ptr) -> u32))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let allocator = full_allocator(e);
                install_sort(e);
                let region = e.mem.alloc(0x100);
                let list = list_of(e, allocator);
                let block_a = block_of(e, 0, region, 2);
                let block_c = block_of(e, 0, region + 0x80, 2);
                e.mem.set_u32(block_a, block_c);
                e.mem.set_u32(list + 0xc, block_a);

                e.mem.set_u32(list + 0x20, region + 0x80);
                e.mem
                    .set_u32(list + 0x24, region + 0xa0 + 0x10 * case.word(0));
                args![list].to_vec()
            })
            .goes_by_address(&[0x00dd_7d00])
            .run()
            .assert_same();
    }
}
mod hkcolor_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkcolor_service;
    const COLOR_SCALE: u32 = 0x0101_e568;

    const FLOAT_TO_INT: u32 = 0x00cb_fef0;

    #[test]
    fn hk_color_rgb_from_floats() {
        Diff::new(entry!(0x00ca_bb30, hkcolor_service::hk_color_rgb_from_floats(f32, f32, f32, f32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0101_e000, 0x1000);
        e.set_global(COLOR_SCALE, 255.0f64);
        e.register(FLOAT_TO_INT, |_, a| Ret {
            eax: f32::from_bits(a[0]) as i32 as u32,
            ..Ret::default()
        });


args![1.0f32, 0.5f32, 0.25f32+0.25*case.word(0) as f32, 0.0f32].to_vec()
}).goes_by_address(&[0x00ca_bb00]).goes_by_address(&[0x00cb_fef0])
.run().assert_same();
    }
}
mod hkcpujobthreadpool_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkcpujobthreadpool_service;
    const API_GET_CURRENT_THREAD: u32 = 0x00fd_f120;

    const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;

    const API_SET_THREAD_IDEAL_PROCESSOR: u32 = 0x00fd_f12c;

    const API_TLS_GET_VALUE: u32 = 0x00fd_f044;

    const API_TLS_SET_VALUE: u32 = 0x00fd_f04c;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const JOB_QUEUE_PROCESS: u32 = 0x00d0_51b0;

    const MEMORY_INIT_THREAD: u32 = 0x00cb_b930;

    const MEMORY_QUIT_THREAD: u32 = 0x00cb_b990;

    const MEMORY_SYSTEM: u32 = 0x00cb_bfc0;

    const MONITOR_RESET: u32 = 0x00cb_0da0;

    const MONITOR_RESIZE: u32 = 0x00cb_0e50;

    const MONITOR_TLS_INDEX: u32 = 0x0126_835c;

    const ROUTER_CONSTRUCT: u32 = 0x00c8_5770;

    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;

    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;

    const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;

    const SEMAPHORE_RELEASE: u32 = 0x00d0_4390;

    const SET_LOCK_MODE: u32 = 0x00c9_0410;

    const THREAD_CLOSE: u32 = 0x00d8_7920;

    const THREAD_CONSTRUCT: u32 = 0x00d8_7910;

    const THREAD_COUNT: u32 = 0x130;

    const THREAD_CREATE: u32 = 0x00d8_7940;

    const THREAD_DESTRUCT: u32 = 0x00d8_7a70;

    const THREAD_NUMBER_TLS_INDEX: u32 = 0x0126_87c8;

    fn pool_with(e: &mut Engine, count: u32) -> u32 {
        let pool = e.mem.alloc(POOL_BYTES);
        e.mem.set_u32(pool + THREAD_COUNT, count);
        pool
    }

    const POOL_BYTES: u32 = 0x150;

    fn creation_info(e: &mut Engine, count: u32, ideal: Option<[u32; 2]>) -> u32 {
        let info = e.mem.alloc(0x20);
        e.mem.set_u32(info, count);
        e.mem.set_u32(info + 4, 0x1111);
        e.mem.set_u32(info + 8, 0x2222);
        e.mem.set_u32(info + 0xc, 0x3333);
        e.mem.set_u32(info + 0x1c, 0x4444);
        if let Some(ideal) = ideal {
            let array = e.mem.alloc(8);
            e.mem.set_u32(array, ideal[0]);
            e.mem.set_u32(array + 4, ideal[1]);
            e.mem.set_u32(info + 0x10, array);
            e.mem.set_u32(info + 0x14, 2);
        }
        info
    }

    fn report_processors(e: &mut Engine, processors: u32) {
        e.register_double(API_GET_SYSTEM_INFO, move |e, a| {
            e.mem.set_u32(a[0] + 0x14, processors);
            Ret::default()
        });
    }

    #[test]
    fn hk_cpu_job_thread_pool_destruct() {
        Diff::new(entry!(
            0x00d2_cf00,
            hkcpujobthreadpool_service::hk_cpu_job_thread_pool_destruct(Ptr)
        ))
        .goes_by_address(&[
            0x00d2_ce90,
            0x00d0_4390,
            0x00d0_4380,
            0x00c9_0410,
            0x00d0_4370,
            0x00d8_7a70,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
            e.set_global(MONITOR_TLS_INDEX, 9u32);
            for address in [
                SEMAPHORE_CONSTRUCT,
                SEMAPHORE_DESTRUCT,
                SEMAPHORE_ACQUIRE,
                SEMAPHORE_RELEASE,
                THREAD_CONSTRUCT,
                THREAD_CLOSE,
                THREAD_CREATE,
                THREAD_DESTRUCT,
                SET_LOCK_MODE,
                JOB_QUEUE_PROCESS,
                ARRAY_RESERVE_MORE,
                ROUTER_CONSTRUCT,
                MEMORY_SYSTEM,
                MEMORY_INIT_THREAD,
                MEMORY_QUIT_THREAD,
                MONITOR_RESIZE,
                MONITOR_RESET,
                API_TLS_GET_VALUE,
                API_TLS_SET_VALUE,
                API_GET_SYSTEM_INFO,
                API_GET_CURRENT_THREAD,
                API_SET_THREAD_IDEAL_PROCESSOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let pool = pool_with(e, 2);
            e.mem.set_u8(pool + 0x13c, 1 - case.word(0) as u8);
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn construct_starts_the_threads_with_ideal_processors_from_the_thread_number() {
        Diff::new(entry!(0x00d2_d110, hkcpujobthreadpool_service::construct_starts_the_threads_with_ideal_processors_from_the_thread_number(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00d2_cda0,0x00d2_cd80,0x00c9_0410]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(THREAD_NUMBER_TLS_INDEX, 7u32);
        e.set_global(MONITOR_TLS_INDEX, 9u32);
        for address in [
            SEMAPHORE_CONSTRUCT,
            SEMAPHORE_DESTRUCT,
            SEMAPHORE_ACQUIRE,
            SEMAPHORE_RELEASE,
            THREAD_CONSTRUCT,
            THREAD_CLOSE,
            THREAD_CREATE,
            THREAD_DESTRUCT,
            SET_LOCK_MODE,
            JOB_QUEUE_PROCESS,
            ARRAY_RESERVE_MORE,
            ROUTER_CONSTRUCT,
            MEMORY_SYSTEM,
            MEMORY_INIT_THREAD,
            MEMORY_QUIT_THREAD,
            MONITOR_RESIZE,
            MONITOR_RESET,
            API_TLS_GET_VALUE,
            API_TLS_SET_VALUE,
            API_GET_SYSTEM_INFO,
            API_GET_CURRENT_THREAD,
            API_SET_THREAD_IDEAL_PROCESSOR,
        ] {
            e.register(address, |_, _| Ret::default());
        }


        report_processors(e, 4);
        let pool = e.mem.alloc(POOL_BYTES);
        let info = creation_info(e, 2, None);
        e.mem.set_u8(pool + 8 + 0x21, 0x77);
        e.mem.set_u8(pool + 0x13c, 0x66+case.word(0) as u8);
args![pool, info].to_vec()
}).run().assert_same();
    }
}
mod hkcrc32streamwriter_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkcrc32streamwriter_service;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_crc32_stream_writer_write() {
        Diff::new(entry!(0x00db_7810, hkcrc32streamwriter_service::hk_crc32_stream_writer_write(Ptr, Ptr, i32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let writer = e.mem.alloc(0x10);
        let text = e.mem.alloc(16);
        e.mem.set_cstr(text, b"123456789");
        assert_eq!(e.call(0x00db_7870, &args![writer, 0u32]).u32(), writer);
        assert_eq!(e.mem.u16(writer + 6), 1);
        assert_eq!(e.mem.u32(writer), 0x010d_538c);
        assert_eq!(e.mem.u32(writer + 8), 0xffff_ffff);
args![writer, text, 9u32-case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkdisplaycone_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaycone_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const FULL_TURN: u32 = 0x0101_ff48;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const QUATERNION_SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0051;

    type AxisCalls = Rc<RefCell<Vec<(Vec4, u32)>>>;

    const FREE_SLOT_DOUBLE: u32 = 0x0900_0052;

    const HALF_F32: u32 = 0x0101_6248;

    const ROTATION_BIAS: u32 = 0x010c_71e0;

    const THREE_F32: u32 = 0x0101_7718;

    const ZERO_F32: u32 = 0x0101_1d78;

    fn cone(e: &mut Engine, direction: Vec4, sides: i32) -> u32 {
        let this = e.mem.alloc(0x90);
        store_vec(e, this + 0x60, APEX);
        store_vec(e, this + 0x70, direction);
        e.mem.set_i32(this + 0x80, sides);
        e.mem.set_f32(this + 0x84, 0.5);
        e.mem.set_f32(this + 0x88, 2.0);
        this
    }

    fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let fresh = e.mem.alloc(capacity * element);
        if size > 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(fresh, &bytes);
        }
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity);
    }

    const APEX: Vec4 = [1.0, 2.0, 3.0, 0.0];

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_display_cone_build_geometry() {
        Diff::new(entry!(
            0x00de_57a0,
            hkdisplaycone_service::hk_display_cone_build_geometry(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00de_54b0, 0x00c9_0940, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(FULL_TURN, std::f64::consts::TAU);
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(FREE_SLOT_DOUBLE, |_, _| Ret::default());
            e.register_double(ARRAY_RESERVE, |e, a| {
                move_array(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register_double(ARRAY_GROW_BY_ONE, |e, a| {
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                move_array(e, a[1], capacity, a[2]);
                Ret::default()
            });
            let calls: AxisCalls = Rc::new(RefCell::new(Vec::new()));
            let record = Rc::clone(&calls);
            e.register_double(QUATERNION_SET_AXIS_ANGLE, move |e, a| {
                let axis = load_vec(e, a[1]);
                record.borrow_mut().push((axis, a[2]));
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            let _ = calls;
            let this = cone(e, [0.0, 0.0, 1.0, 0.0], 4 + case.word(0) as i32);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_display_cone_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_58c0,
            hkdisplaycone_service::hk_display_cone_get_wireframe_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00de_54b0, 0x00c9_08c0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(FULL_TURN, std::f64::consts::TAU);
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(FREE_SLOT_DOUBLE, |_, _| Ret::default());
            e.register_double(ARRAY_RESERVE, |e, a| {
                move_array(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register_double(ARRAY_GROW_BY_ONE, |e, a| {
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                move_array(e, a[1], capacity, a[2]);
                Ret::default()
            });
            let calls: AxisCalls = Rc::new(RefCell::new(Vec::new()));
            let record = Rc::clone(&calls);
            e.register_double(QUATERNION_SET_AXIS_ANGLE, move |e, a| {
                let axis = load_vec(e, a[1]);
                record.borrow_mut().push((axis, a[2]));
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            let _ = calls;
            let this = cone(e, [0.0, 0.0, 1.0, 0.0], 4);
            let out = e.mem.alloc(0x10);
            args![this, out, 0x6666u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplaysemicircle_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaysemicircle_service;
    use engine_typed::havok::command_and_memory_ops::HkDisplaySemiCircle;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ROTATION_SET_AXIS_ANGLE: u32 = 0x00cb_2e30;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const RESERVE_DOUBLE: u32 = ARRAY_RESERVE;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    fn install_rotation(e: &mut Engine) {
        e.register(ROTATION_DOUBLE, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            Ret::default()
        });
        e.register(ROTATE_DOUBLE, |e, a| {
            let angle = e.mem.f32(a[1]);
            let lane = e.mem.f32(a[2]) + angle;
            e.mem.set_f32(a[0], lane);
            for i in 1..4 {
                let value = e.mem.u32(a[2] + 4 * i);
                e.mem.set_u32(a[0] + 4 * i, value);
            }
            Ret::default()
        });
    }

    fn install_router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register(MEMORY_ROUTER, |e, _| {
            let router = e.mem.u32(0x4800_0000);
            Ret {
                eax: router,
                ..Ret::default()
            }
        });
        e.map(0x4800_0000, 0x1000);
        e.mem.set_u32(0x4800_0000, router);
        e.register(ALLOCATE_DOUBLE, |e, a| Ret {
            eax: aligned(e, a[1]),
            ..Ret::default()
        });
        e.register(FREE_DOUBLE, |_, _| Ret::default());
        allocator
    }

    fn semicircle(e: &mut Engine, start: f32, end: f32, radius: f32, segments: i32) -> u32 {
        let this = aligned(e, 0xa0);
        for (offset, lanes) in [
            (0x60u32, [0.0f32, 0.0, 1.0, 0.0]),
            (0x70, [1.0, 0.0, 0.0, 0.0]),
            (0x80, [10.0, 20.0, 30.0, 1.0]),
        ] {
            for (i, lane) in lanes.into_iter().enumerate() {
                e.mem.set_f32(this + offset + 4 * i as u32, lane);
            }
        }
        e.mem.set_f32(this + 0x90, start);
        e.mem.set_f32(this + 0x94, end);
        e.mem.set_f32(this + 0x98, radius);
        e.mem.set_i32(this + 0x9c, segments);
        this
    }

    const ALLOCATE_DOUBLE: u32 = 0x4800_0004;

    const FREE_DOUBLE: u32 = 0x4800_0010;

    const ROTATE_DOUBLE: u32 = SET_ROTATED_DIR;

    const ROTATION_DOUBLE: u32 = ROTATION_SET_AXIS_ANGLE;

    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;

    #[test]
    fn hk_display_semi_circle_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_4c40,
            hkdisplaysemicircle_service::hk_display_semi_circle_get_wireframe_geometry(
                Ptr<HkDisplaySemiCircle>,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[0x00de_4af0, 0x00c9_08c0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install_router(e);
            install_rotation(e);
            e.register(RESERVE_DOUBLE, |e, a| {
                let data = aligned(e, a[2] * 16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let this = semicircle(e, 0.25, 2.25, 2.0, 4);
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(out + 8, 0x8000_0000);

            args![this, out, 0x1234u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_display_semi_circle_build_geometry() {
        Diff::new(entry!(
            0x00de_4d20,
            hkdisplaysemicircle_service::hk_display_semi_circle_build_geometry(
                Ptr<HkDisplaySemiCircle>,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00de_4af0, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install_router(e);
            install_rotation(e);
            e.register(RESERVE_DOUBLE, |e, a| {
                let data = aligned(e, a[2] * 16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            e.register(ARRAY_GROW_BY_ONE, |e, a| {
                let data = aligned(e, 0x100);
                let size = e.mem.u32(a[1] + 4);
                for word in 0..size * 4 {
                    let value = e.mem.u32(e.mem.u32(a[1]) + 4 * word);
                    e.mem.set_u32(data + 4 * word, value);
                }
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 16);
                Ret::default()
            });
            let this = semicircle(e, 0.25, 2.25 + case.word(0) as f32, 2.0, 0);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplayserializeistream_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayserializeistream_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;

    fn floats(values: &[f32]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|v| v.to_bits().to_le_bytes())
            .collect()
    }

    fn install_arrays(e: &mut Engine) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE_DOUBLE, |e, a| Ret {
            eax: aligned(e, a[1]),
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, capacity) = (a[1], a[2]);
            let data = aligned(e, capacity * 16);
            let old = e.mem.u32(array);
            for word in 0..e.mem.u32(array + 4) * 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(data + 4 * word, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }

    fn install_reader(e: &mut Engine, bytes: &[u8]) -> Stream {
        let stream: Stream = Rc::new(RefCell::new(bytes.iter().copied().collect()));
        let source = Rc::clone(&stream);
        e.register_double(READ_ARRAY_GENERIC, move |e, a| {
            for i in 0..a[2].wrapping_mul(a[3]) {
                let Some(byte) = source.borrow_mut().pop_front() else {
                    break;
                };
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        stream
    }

    fn words(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    const ALLOCATE_DOUBLE: u32 = 0x4a00_0004;

    type Stream = Rc<RefCell<std::collections::VecDeque<u8>>>;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    #[test]
    fn hk_display_serialize_i_stream_read_geometry() {
        Diff::new(entry!(
            0x00dd_acd0,
            hkdisplayserializeistream_service::hk_display_serialize_i_stream_read_geometry(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[
            0x00dd_8fe0,
            0x00c8_5750,
            0x00c9_08c0,
            0x00dd_ac60,
            0x00dd_ac00,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install_arrays(e);
            let mut bytes = words(&[2]);
            bytes.extend(floats(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]));
            bytes.extend(words(&[1, 7, 8, 9]));
            install_reader(e, &bytes);
            let geometry = e.mem.alloc(0x18);
            for array in [0, 0xc] {
                e.mem.set_u32(geometry + array + 8, 0x8000_0000);
            }
            args![0x1000u32 + 4 * case.word(0), geometry].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkfreelist_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkfreelist_service;
    use engine_typed::havok::HAVOK;

    fn block_of(e: &mut Engine, next: u32, first: u32, count: u32) -> u32 {
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, next);
        e.mem.set_u32(block + 8, first);
        e.mem.set_u32(block + 0xc, count);
        block
    }

    #[test]
    fn hk_free_list_add_space() {
        Diff::new(entry!(0x00dd_7540, hkfreelist_service::hk_free_list_add_space(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let list = e.mem.alloc(0x34);
                e.mem.set_u32(list + 4, 0x20);
                e.mem.set_u32(list + 0xc, 0x1111);
                e.mem.set_u32(list + 0x28, 5 - case.word(0));
                let next_spare = block_of(e, 0, 0, 0);
                let spare = block_of(e, next_spare, 0x9000, 4);
                e.mem.set_u32(list + 0x10, spare);
                args![list].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkdisplaycylinder_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaycylinder_state;
    type Vec4 = [f32; 4];

    const FULL_TURN: u32 = 0x0101_ff48;

    const QUATERNION_MULTIPLY: u32 = 0x00c6_6320;

    const QUATERNION_SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    const UNIT_X: u32 = 0x010c_7180;

    const UNIT_Y: u32 = 0x010c_7190;

    const UNIT_Z: u32 = 0x010c_71a0;

    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0031;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ROTATION_BIAS: u32 = 0x010c_71e0;

    const THREE_F32: u32 = 0x0101_7718;

    const ZERO_F32: u32 = 0x0101_1d78;

    fn cylinder(e: &mut Engine, end_a: Vec4, end_b: Vec4, sides: i32, segments: i32) -> u32 {
        let this = e.mem.alloc(0x90);
        let a = e.mem.alloc(0x10);
        let b = e.mem.alloc(0x10);
        store_vec(e, a, end_a);
        store_vec(e, b, end_b);
        e.call(0x00d5_8510, &args![this, a, b, 1.0f32, sides, segments]);
        this
    }

    fn multiply(a: Vec4, b: Vec4) -> Vec4 {
        let cross = [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ];
        let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        [
            a[3] * b[0] + b[3] * a[0] + cross[0],
            a[3] * b[1] + b[3] * a[1] + cross[1],
            a[3] * b[2] + b[3] * a[2] + cross[2],
            a[3] * b[3] - dot,
        ]
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_display_cylinder_build_geometry() {
        Diff::new(entry!(
            0x00d5_8590,
            hkdisplaycylinder_state::hk_display_cylinder_build_geometry(Ptr)
        ))
        .goes_by_address(&[0x00cb_2450, 0x00c8_5750, 0x00c9_08c0, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(FULL_TURN, std::f64::consts::TAU);
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            store_vec(e, UNIT_X, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, UNIT_Y, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, UNIT_Z, [0.0, 0.0, 1.0, 0.0]);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(ARRAY_RESERVE, |e, a| {
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                let fresh = e.mem.alloc(a[2] * a[3]);
                if size > 0 {
                    let bytes = e.mem.bytes(old, size * a[3]);
                    e.mem.write(fresh, &bytes);
                }
                e.mem.set_u32(a[1], fresh);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            e.register_double(QUATERNION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            e.register_double(QUATERNION_MULTIPLY, |e, a| {
                let product = multiply(load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], product);
                Ret::default()
            });

            let this = cylinder(
                e,
                [0.0, 2.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
                3 + case.word(0) as i32,
                1,
            );
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplayconvex_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayconvex_vector;
    type Vec4 = [f32; 4];

    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;

    fn install_grow(e: &mut Engine) {
        e.register_double(ARRAY_GROW_BY_ONE, |e, a| {
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
            let fresh = e.mem.alloc(capacity * a[2]);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * a[2]);
                e.mem.write(fresh, &bytes);
            }
            e.mem.set_u32(a[1], fresh);
            e.mem.set_u32(a[1] + 8, capacity);
            Ret::default()
        });
    }

    fn shape(e: &mut Engine) -> (u32, Vec<Vec4>) {
        let this = e.mem.alloc(0xa0);
        let block = e.mem.alloc(0x18);
        let vertices: Vec<Vec4> = (0..4u8)
            .map(|i| {
                let i = f32::from(i);
                [i, 10.0 + i, 20.0 + i, 30.0 + i]
            })
            .collect();
        let data = e.mem.alloc(0x40);
        for (i, v) in vertices.iter().enumerate() {
            store_vec(e, data + 0x10 * i as u32, *v);
        }
        e.mem.set_u32(block, data);
        e.mem.set_u32(block + 4, 4);
        e.mem.set_u32(block + 8, 4);
        let records = e.mem.alloc(0x20);
        for (i, record) in [[0u32, 1, 2, 0xffff_ffff], [1, 2, 3, 0xffff_ffff]]
            .iter()
            .enumerate()
        {
            for (lane, word) in record.iter().enumerate() {
                e.mem
                    .set_u32(records + 0x10 * i as u32 + 4 * lane as u32, *word);
            }
        }
        e.mem.set_u32(block + 0xc, records);
        e.mem.set_u32(block + 0x10, 2);
        e.mem.set_u32(block + 0x14, 2);
        e.mem.set_u32(this + 8, block);
        (this, vertices)
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_display_convex_get_wireframe_geometry() {
        Diff::new(entry!(
            0x00de_1d70,
            hkdisplayconvex_vector::hk_display_convex_get_wireframe_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install_grow(e);
            let (this, _v) = shape(e);
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(out + 8, 0x8000_0000);
            args![this, out, 0x7777u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdisplaycylinder_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplaycylinder_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_display_cylinder_constructor() {
        Diff::new(entry!(0x00d5_8510, hkdisplaycylinder_vector::hk_display_cylinder_constructor(Ptr, Ptr, Ptr, f32, i32, i32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let this = e.mem.alloc(0x90);
                for offset in (0..0x90).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef);
                }
                let a = e.mem.alloc(0x10);
                let b = e.mem.alloc(0x10);
                store_vec(e, a, [1.0, 2.0, 3.0, 4.0]);
                store_vec(e, b, [5.0, 6.0, 7.0, 8.0]);
                let radius = f32::from_bits(0x7f80_0001);
                args![this, a, b, radius, 12i32+case.word(0) as i32, -3i32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkdisplayplane_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayplane_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const A: Vec4 = [1.0, 2.0, 3.0, 4.0];

    const B: Vec4 = [10.0, 20.0, 30.0, 40.0];

    const C: Vec4 = [-1.0, 4.0, 2.0, 7.0];

    const D: Vec4 = [2.0, 3.0, 5.0, 6.0];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn builds_the_header_and_copies_the_vectors() {
        Diff::new(entry!(0x00de_4f20, hkdisplayplane_vector::builds_the_header_and_copies_the_vectors(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let this = e.mem.alloc(0xa0);
                for offset in (0..0xa0).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef);
                }
                let pointers: Vec<u32> = [A, B, C, D]
                    .iter()
                    .map(|v| {
                        let p = e.mem.alloc(0x10);
                        store_vec(e, p, *v);
                        p
                    })
                    .collect();
                args![this, pointers[0], pointers[1], pointers[2], pointers[3-case.word(0) as usize]].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn builds_the_header_and_zeroes_the_vectors() {
        Diff::new(entry!(0x00de_4ff0, hkdisplayplane_vector::builds_the_header_and_zeroes_the_vectors(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let this = e.mem.alloc(0xa0);
                for offset in (0..0xa0).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef-case.word(0));
                }
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkdisplayserializeostream_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::command_and_memory_ops::hkdisplayserializeostream_vector;
    const QUATERNION_SET: u32 = 0x00cb_26e0;

    const WRITE_ARRAY_FLOAT32: u32 = 0x00d6_0b00;

    #[test]
    fn hk_display_serialize_o_stream_write_transform() {
        Diff::new(entry!(0x00dd_a740, hkdisplayserializeostream_vector::hk_display_serialize_o_stream_write_transform(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.register(QUATERNION_SET, |e, a| {
                    for row in 0..3 {
                        let value = e.mem.u32(a[1] + 0x10 * row);
                        e.mem.set_u32(a[0] + 4 * row, value);
                    }
                    e.mem.set_u32(a[0] + 12, 0x3f80_0000);
                    Ret::default()
                });

                let written = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
                let log = std::rc::Rc::clone(&written);
                e.register_double(WRITE_ARRAY_FLOAT32, move |e, a| {
                    let words: Vec<u32> = (0..a[2]).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                    log.borrow_mut().push(words);
                    Ret {
                        eax: 0x55,
                        ..Ret::default()
                    }
                });
                let transform = (e.mem.alloc(0x50) + 15) & !15;
                for row in 0..4u32 {
                    for lane in 0..4u32 {
                        e.mem
                            .set_u32(transform + 0x10 * row + 4 * lane, 0x100 * (row + 1) + lane+case.word(0));
                    }
                }
                args![0x1000u32, transform].to_vec()
            })
            .goes_by_address(&[0x00cb_26e0, 0x00d6_0b00])
            .run()
            .assert_same();
    }
}
