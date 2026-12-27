//! Differential fixtures adapted from the corresponding engine-bs unit tests.
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::bs_core::memorypool::POOLS_BY_ADDRESS;
mod abstractheap_cases {
    use super::*;
    use engine_typed::bs_core::{abstractheap, BS_CORE};
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const FREE_LIST_REMOVE: u32 = 0x00aa_9e50;
    const FREE_BLOCK_INSERT: u32 = 0x00aa_9d30;
    const BLOCK_MERGE: u32 = 0x00aa_9bd0;
    const FORMAT: u32 = 0x0040_6d00;
    const MESSAGE_HANDLER: u32 = 0x011f_6388;
    use abstractheap::AbstractHeap;
    mod b004_tests {
        use super::*;
        fn heap(e: &mut Engine, page_size: u32) -> u32 {
            let heap = e.mem.alloc(0x2100);
            e.mem.set_u32(heap + 8, 8);
            e.mem.set_u32(heap + 0xc, 0x20);
            e.mem.set_u32(heap + 0x10, page_size);
            e.mem.set_u32(heap + 0x2044, heap + 0x44 + 8 * 0x3ff);
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(FREE_LIST_REMOVE, |_, _| Ret::default());
            e.register(FREE_BLOCK_INSERT, |_, _| Ret::default());
            e.register(BLOCK_MERGE, |_, _| Ret::default());
            e.register(FORMAT, |_, _| Ret::default());
            e.map(MESSAGE_HANDLER, 4);
            heap
        }

        #[test]
        fn fn_00aaa6e0_matches() {
            Diff::new(entry!(
                0x00aa_a6e0,
                abstractheap::fn_00aaa6e0(Ptr, u32, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let block = e.mem.alloc(0x10);
                e.mem.set_u32(block, 0x1111);
                e.mem.set_u32(block + 4, 0xffff_ffff);
                args![block, 0x40u32, 7u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa9ca0_matches() {
            Diff::new(entry!(
                0x00aa_9ca0,
                abstractheap::fn_00aa9ca0(Ptr<AbstractHeap>, Ptr)
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, c| {
                let block = e.mem.alloc(0x10);
                e.mem.set_u32(block, 0x1111);
                e.mem.set_u32(block + 4, 0xffff_ffff);
                e.call(0x00aa_a6e0, &args![block, 0x40u32, 7u32]);

                let heap = e.mem.alloc(0x2100);
                if c.word(0) == 1 {
                    let tail = e.mem.alloc(0x10);
                    e.mem.set_u32(heap + 0x3c, tail);
                }
                args![heap, block].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn abstract_heap_base_allocate_matches() {
            Diff::new(entry!(
                0x00aa_8f50,
                abstractheap::abstract_heap_base_allocate(Ptr<AbstractHeap>, u32) -> u32
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
            ])])
            .setup(|e, c| {
                let mode = c.word(0);
                let heap = heap(e, if (1..=5).contains(&mode) { 0x1000 } else { 0 });
                let memory = e.mem.alloc(0x5000);
                let vt = e.mem.alloc(0x40);
                e.mem.set_u32(heap, vt);
                e.mem.set_u32(vt + 0x38, 0x0050_0450);
                e.mem.set_u32(heap + 0x30, memory);
                e.mem
                    .set_u32(heap + 0x14, if mode == 4 { 0x10 } else { 0x4000 });
                e.mem.set_u32(
                    heap + 0x1c,
                    if (2..=4).contains(&mode) { 0x10 } else { 0x100 },
                );
                e.mem.set_u32(heap + 0x24, 0x10);
                e.mem
                    .set_u32(heap + 0x28, if mode == 0 { 0x300 } else { 0 });
                e.register_double(0x0050_0450, move |e, a| {
                    assert_eq!(a, [heap, memory, 0x10, 0x20]);
                    if mode == 3 {
                        return 0u32.into_ret();
                    }
                    e.mem.set_u32(heap + 0x1c, 0x20);
                    0x10u32.into_ret()
                });
                e.register_double(0x00fd_f114, move |_, a| {
                    assert_eq!(a[1], if matches!(mode, 10 | 11) { 0x30 } else { 0x20 });
                    if matches!(mode, 5 | 8 | 11) {
                        0u32.into_ret()
                    } else {
                        a[0].into_ret()
                    }
                });
                if matches!(mode, 2 | 7 | 10) {
                    let handler = e.mem.alloc(4);
                    e.mem.set_u32(handler, vt);
                    e.mem.set_u32(vt + 0x14, 0x0050_0460);
                    e.set_global(MESSAGE_HANDLER, handler);
                    e.register(0x0050_0460, |_, a| {
                        assert_eq!(a[1], 2);
                        Ret::default()
                    });
                }
                let requested = match mode {
                    0 => 1u32,
                    13 => 0x2100,
                    14 => 0x2000,
                    15 => 0x1100,
                    _ => 0x13,
                };
                if (6..=13).contains(&mode) || mode == 16 {
                    // Exact fit, split, or skip a short candidate in the large list.
                    let mut list = heap + 0x44 + 2 * 8;
                    let block = memory + if mode == 13 { 0x2200 } else { 0x100 };
                    let size = match mode {
                        6..=8 => 0x18,
                        13 => 0x2100,
                        _ => 0x80,
                    };
                    if mode == 12 || mode == 16 {
                        let first = heap + 0x44 + 8 * 8;
                        e.mem.set_u32(heap + 0x2058, 1);
                        e.mem
                            .set_u32(heap + 0x205c, if mode == 12 { first } else { heap + 0x44 });
                        e.mem.set_u32(heap + 0x2064, heap + 0x44 + 64 * 8);
                        list = first + 8;
                    }
                    let mut head = block;
                    if mode == 13 {
                        list = heap + 0x2048;
                        head = memory;
                        e.mem.set_u32(head + 4, 0x2108);
                        e.mem.set_u32(head + 0xc, block);
                    }
                    e.mem.set_u32(list, head);
                    e.mem.set_u32(list + 4, block);
                    e.mem.set_u32(
                        block + 4,
                        size | if matches!(mode, 7 | 8 | 10 | 11) {
                            0x2000_0000
                        } else {
                            0
                        },
                    );
                    if mode == 9 {
                        e.mem.set_u32(heap + 0x3c, block);
                    }
                    e.register_double(FREE_LIST_REMOVE, move |_, a| {
                        assert_eq!(a, [heap, list, block]);
                        Ret::default()
                    });
                }
                args![heap, requested].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsblockmemheap_cases {
    use super::*;
    use engine_typed::bs_core::{bsblockmemheap, BS_CORE};

    mod b035_tests {
        use super::*;
        fn map(e: &mut Engine) -> u32 {
            let vtable = e.mem.alloc(0x18);
            for slot in (4..0x18).step_by(4) {
                e.mem.set_u32(vtable + slot, 0x7000_0000 + slot);
            }
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, vtable);
            let table = e.mem.alloc(8);
            e.mem.set_u32(this + 8, table);
            e.register(HASH, |_, a| (a[1] & 1).into_ret());
            e.register(EQUAL, |_, a| (a[1] == a[2]).into_ret());
            e.register(SET, |e, a| {
                e.mem.set_u32(a[1] + 4, a[2]);
                e.mem.set_u32(a[1] + 8, a[3]);
                Ret::default()
            });
            e.register(CLEAR, |_, _| Ret::default());
            e.register(NEW, |e, _| e.mem.alloc(0xc).into_ret());
            this
        }
        const HASH: u32 = 0x7000_0004;
        const EQUAL: u32 = 0x7000_0008;
        const SET: u32 = 0x7000_000c;
        const CLEAR: u32 = 0x7000_0010;
        const NEW: u32 = 0x7000_0014;

        #[test]
        fn bs_map_base_block_mem_page_set_at_matches() {
            Diff::new(entry!(
                0x00aa_4860,
                bsblockmemheap::bs_map_base_block_mem_page_set_at(Ptr, u32, u32)
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let this = map(e);
                let table = e.mem.u32(this + 8);
                if c.word(0) != 0 {
                    let head = e.mem.alloc(12);
                    let tail = e.mem.alloc(12);
                    e.mem.set_u32(table + 4, head);
                    e.mem.set_u32(head, tail);
                    e.mem.set_u32(head + 4, 1);
                    e.mem.set_u32(tail + 4, if c.word(0) == 1 { 3 } else { 5 });
                    e.mem.set_u32(this + 12, 2);
                }
                args![this, 3u32, 0x30u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bscoremessage_cases {
    use super::*;
    use engine_typed::bs_core::bscoremessage;
    const CORE_MESSAGE_DESTRUCTOR: u32 = 0x00aa_4c80;
    const HEAP_FREE: u32 = 0x00aa_4060;
    mod n082_tests {
        use super::*;

        #[test]
        fn bs_core_message_scalar_deleting_destructor_matches() {
            Diff::new(entry!(0x00aa_4d00,
 bscoremessage::bs_core_message_scalar_deleting_destructor(Ptr, u32) -> Ptr))
            .inputs(&[engine_core::typed::diff::Input::Of(&[2, 3])])
            .setup(|e, c| {
                e.register(CORE_MESSAGE_DESTRUCTOR, |_, _| Ret::default());
                e.register(HEAP_FREE, |_, _| Ret::default());
                vec![0x5000, c.word(0)]
            })
            .run()
            .assert_same();
        }
    }
}
mod bsperformancetimer_cases {
    use super::*;
    use engine_typed::bs_core::{bsperformancetimer, BS_CORE};

    mod tests {
        use super::*;

        #[test]
        fn bs_performance_timer_manager_register_matches() {
            Diff::new(entry!(0x0045_d260,bsperformancetimer::bs_performance_timer_manager_register(Ptr, u32, u32, u32, u32) -> Ptr)).family(&BS_CORE).setup(|_e,_|{


args![0x1234, 1, 2, 3, 4].to_vec()
}).run().assert_same();
        }
    }
}
mod bsprecisiontimer_cases {
    use super::*;
    use engine_typed::bs_core::{bsprecisiontimer, BS_CORE};
    const QUERY_PERFORMANCE_COUNTER: u32 = 0x00fd_f0a0;
    mod physics_work_ahead_tests {
        use super::*;

        #[test]
        fn bs_precision_timer_get_timer_matches() {
            Diff::new(entry!(0x00aa_4d80,bsprecisiontimer::bs_precision_timer_get_timer() -> u64))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(QUERY_PERFORMANCE_COUNTER, |e, a| {
                        // The local starts out zero.

                        e.mem.set_u64(a[0], 0x0000_0123_89ab_cdef);
                        1u32.into_ret()
                    });
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod bsrandom_cases {
    use super::*;
    use engine_typed::bs_core::{bsrandom, BS_CORE};
    const MAG01: u32 = 0x011a_c3b0;
    const STATE_SIZE: u32 = 0x270;
    use bsrandom::BSRandom;
    mod tests {
        use super::*;
        fn engine(e: &mut Engine) {
            e.map(MAG01, 8);
            e.mem.set_u32(MAG01, 0);
            e.mem.set_u32(MAG01 + 4, MAGIC);
        }
        fn generator(e: &mut Engine, index: u32) -> (Ptr<BSRandom>, Vec<u32>) {
            let object = e.new_object::<BSRandom>();
            let mut state = Vec::new();
            for k in 0..STATE_SIZE {
                let word = k.wrapping_mul(0x9e37_79b9).wrapping_add(1);
                e.mem.set_u32(object.addr() + 8 + 4 * k, word);
                state.push(word);
            }
            e.set(object, BSRandom::mti, index);
            (object, state)
        }
        const MAGIC: u32 = 0x9908_b0df;

        #[test]
        fn bs_random_bs_random_matches() {
            Diff::new(entry!(
                0x00aa_5140,
                bsrandom::bs_random_bs_random(Ptr<BSRandom>) -> Ptr<BSRandom>
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                engine(e);
                let object = e.mem.alloc(0x9cc);
                e.mem.write(object, &[0xcd; 0x20]);
                args![object].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa51a0_matches() {
            Diff::new(entry!(
                0x00aa_51a0,
                bsrandom::fn_00aa51a0(Ptr<BSRandom>, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                engine(e);
                let object = e.new_object::<BSRandom>();
                e.set(object, BSRandom::mti, 0x271);
                args![object, 0x1234_5678u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_random_unsigned_int_matches() {
            Diff::new(entry!(
                0x00aa_5230,
                bsrandom::bs_random_unsigned_int(Ptr<BSRandom>, u32) -> u32
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(|e, c| {
                engine(e);
                e.register(0x00fd_f060, |_, _| 0x709a_6ab5u32.into_ret());
                let (index, maximum) = match c.word(0) {
                    0 => (5, 0u32),
                    1 => (5, 0x7fff),
                    2 => (STATE_SIZE - 1, u32::MAX),
                    3 => (STATE_SIZE, 37),
                    4 => (STATE_SIZE + 1, 0x7fff),
                    _ => (5, 73),
                };
                let (object, _) = generator(e, index);
                args![object, maximum].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aa5170_matches() {
            Diff::new(entry!(
                0x00aa_5170,
                bsrandom::fn_00aa5170(Ptr<BSRandom>, u32) -> Ptr<BSRandom>
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let random = e.new_object::<BSRandom>();
                e.set(random, BSRandom::rseed, 9);
                e.set(random, BSRandom::rseed_sp, 5);
                args![random, 7u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa5220_matches() {
            Diff::new(entry!(0x00aa_5220, bsrandom::fn_00aa5220(Ptr<BSRandom>)))
                .family(&BS_CORE)
                .setup(|_e, _| args![0u32].to_vec())
                .run()
                .assert_same();
        }
    }
}
mod bsreadwritelock_cases {
    use super::*;
    use engine_typed::bs_core::{bsreadwritelock, BS_CORE};
    const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
    const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
    const SLEEP: u32 = 0x00fd_f104;
    mod tests {
        use super::*;
        fn setup(e: &mut Engine) {
            e.register(GET_CURRENT_THREAD_ID, |_, _| 7u32.into_ret());
            e.register(INTERLOCKED_COMPARE_EXCHANGE, |e, a| {
                let old = e.mem.u32(a[0]);
                if old == a[2] {
                    e.mem.set_u32(a[0], a[1]);
                }
                old.into_ret()
            });
            e.register(SLEEP, |e, _| {
                let lock = e.mem.u32(0x0370_0000);
                let word = e.mem.u32(lock);
                e.mem.set_u32(lock, word & 0x8000_0000);
                Ret::default()
            });
            e.map(0x0370_0000, 4);
        }

        #[test]
        fn bs_read_write_lock_lock_for_write_matches() {
            Diff::new(entry!(
                0x00aa_6060,
                bsreadwritelock::bs_read_write_lock_lock_for_write(Ptr)
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                setup(e);
                let lock = e.mem.alloc(8);
                e.mem.set_u32(0x0370_0000, lock);
                match c.word(0) {
                    0 => {
                        e.mem.set_u32(lock, 0x80000001);
                        e.mem.set_u32(lock + 4, 7);
                    }
                    1 => e.mem.set_u32(lock, 0),
                    2 => e.mem.set_u32(lock, 3),
                    _ => {
                        e.mem.set_u32(lock, 0x80000001);
                        e.mem.set_u32(lock + 4, 8);
                        let mut sleeps = 0;
                        e.register_double(SLEEP, move |e, _| {
                            sleeps += 1;
                            assert!(sleeps <= 2);
                            // The previous writer leaves, two readers enter, then both finish.
                            e.mem.set_u32(lock + 4, 0);
                            e.mem
                                .set_u32(lock, if sleeps == 1 { 2 } else { 0x80000000 });
                            Ret::default()
                        });
                    }
                }
                args![lock].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsthread_xenon_cases {
    use super::*;
    use engine_typed::bs_core::{bsthread_xenon, BS_CORE};
    const GET_CURRENT_THREAD: u32 = 0x00fd_f120;
    const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
    const CREATE_THREAD: u32 = 0x00fd_f124;
    use bsthread_xenon::BSThread;
    mod tests {
        use super::*;
        fn thread_engine(e: &mut Engine) {
            for slot in [
                0x00fd_f054,
                0x00fd_f058,
                0x00fd_f05c,
                0x00fd_f100,
                0x00fd_f07c,
                0x00fd_f120,
                0x00fd_f1d0,
                0x00fd_f124,
                0x00fd_f158,
                0x00fd_f11c,
            ] {
                e.register(slot, |_, _| Ret::default());
            }
            e.register(GET_CURRENT_THREAD, |_, _| 0xFFFF_FFFEu32.into_ret());
            e.register(GET_CURRENT_THREAD_ID, |_, _| 77u32.into_ret());
            e.register(CREATE_THREAD, |e, a| {
                e.mem.set_u32(a[5], 99);
                0x1234u32.into_ret()
            });
            e.call_log = Some(vec![]);
        }

        #[test]
        fn bs_thread_bs_thread_matches() {
            Diff::new(entry!(
                0x00aa_6360,
                bsthread_xenon::bs_thread_bs_thread(Ptr<BSThread>) -> Ptr<BSThread>
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                thread_engine(e);
                let t: Ptr<BSThread> = e.new_object();
                for off in (0..0x30).step_by(4) {
                    e.mem.set_u32(t.addr() + off, 0xAAAA_AAAA);
                }
                args![t].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa63c0_matches() {
            Diff::new(entry!(
                0x00aa_63c0,
                bsthread_xenon::fn_00aa63c0(Ptr<BSThread>)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                thread_engine(e);
                let t: Ptr<BSThread> = e.new_object();
                e.set(t, BSThread::m_ThreadHandle, 0x55);
                e.set(t, BSThread::bThreadIsActive, true);
                args![t].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa64f0_matches() {
            Diff::new(entry!(
                0x00aa_64f0,
                bsthread_xenon::fn_00aa64f0(Ptr<BSThread>)
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 0x456])])
            .setup(|e, c| {
                thread_engine(e);
                let t: Ptr<BSThread> = e.new_object();
                e.set(t, BSThread::m_ThreadHandle, c.word(0));
                e.set(t, BSThread::bThreadIsActive, true);
                args![t].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_thread_initialize_matches() {
            Diff::new(entry!(
                0x00aa_6430,
                bsthread_xenon::bs_thread_initialize(Ptr<BSThread>, u32, u32, bool)
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                thread_engine(e);
                let t: Ptr<BSThread> = e.new_object();
                let mode = c.word(0);
                if mode == 0 {
                    e.set(t, BSThread::m_ThreadHandle, 0x77);
                }
                if mode == 3 {
                    e.register(CREATE_THREAD, |_, _| 0u32.into_ret());
                }
                e.register_double(0x00fd_f11c, move |e, a| {
                    assert_eq!(a, [0x1234, u32::MAX]);
                    e.set(t, BSThread::m_ThreadHandle, 0x5678);
                    Ret::default()
                });
                args![t, 0x3000u32, 4u32, mode == 2].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa64d0_matches() {
            Diff::new(entry!(
                0x00aa_64d0,
                bsthread_xenon::fn_00aa64d0(Ptr<BSThread>) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                thread_engine(e);
                let t: Ptr<BSThread> = e.new_object();
                e.put_vtable(0x0300_0000, &[0, 0x0300_1000]);
                e.set(t, BSThread::vtable, 0x0300_0000);
                e.register(0x0300_1000, |_, a| (a[0] + 1).into_ret());
                args![t].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_thread_set_name_matches() {
            Diff::new(entry!(
                0x00aa_6540,
                bsthread_xenon::bs_thread_set_name(Ptr<BSThread>, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                thread_engine(e);
                let t: Ptr<BSThread> = e.new_object();
                args![t, 1u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_thread_set_thread_processor_matches() {
            Diff::new(entry!(
                0x00aa_6550,
                bsthread_xenon::bs_thread_set_thread_processor(Ptr<BSThread>, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                thread_engine(e);
                let t: Ptr<BSThread> = e.new_object();
                e.call(0x00aa6540, &args![t, 1u32]);
                args![t, 2u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_thread_set_thread_priority_matches() {
            Diff::new(entry!(
                0x00aa_6560,
                bsthread_xenon::bs_thread_set_thread_priority(Ptr<BSThread>, i32)
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 0x456])])
            .setup(|e, c| {
                thread_engine(e);
                let t: Ptr<BSThread> = e.new_object();
                e.set(t, BSThread::m_ThreadHandle, c.word(0));
                args![t, 2i32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bstimer_cases {
    use super::*;
    use engine_typed::bs_core::{bstimer, BS_CORE};
    const ZERO: u32 = 0x0101_2060;
    const MILLISECONDS_TO_SECONDS: u32 = 0x0101_6978;
    const GLOBAL_TIME_MULTIPLIER: u32 = 0x011a_c3a0;
    const GLOBAL_TIME_MULTIPLIER_TARGET: u32 = 0x011a_c3a4;
    const GLOBAL_TIME_MULTIPLIER_RATE: u32 = 0x011a_c3ac;
    const GET_TICK_COUNT_IMPORT: u32 = 0x00fd_f060;
    use bstimer::BSTimer;
    mod b012_tests {
        use super::*;
        fn engine(e: &mut Engine) {
            e.map(0x011a_c000, 0x1000);
            e.register(GET_TICK_COUNT_IMPORT, |_, _| 5000u32.into_ret());
        }

        #[test]
        fn bs_timer_set_global_time_multiplier_matches() {
            Diff::new(entry!(
                0x00aa_4db0,
                bstimer::bs_timer_set_global_time_multiplier(Ptr<BSTimer>, u32, u32)
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
            .setup(|e, c| {
                engine(e);
                let mode = c.word(0);
                let this = Ptr::<BSTimer>::new(if mode == 6 {
                    GLOBAL_TIME_MULTIPLIER_TARGET - 0x1c
                } else {
                    e.mem.alloc(0x20)
                });
                e.mem
                    .set_u8(this.addr() + 0x1c, u8::from(matches!(mode, 1 | 2 | 6)));
                e.mem.set_f32(GLOBAL_TIME_MULTIPLIER, 1.375);
                e.set(this, BSTimer::fDelta, 0.07123);
                let value = match mode {
                    3 => 1.375f32.to_bits(),
                    4 | 5 => 0x7f80_4321,
                    6 => 2.0f32.to_bits(),
                    _ => 1.93783f32.to_bits(),
                };
                let immediate = if mode == 2 { 1u32 } else { 0x100 };
                if mode == 5 {
                    e.mem.set_u8(this.addr() + 0x1c, 1);
                }
                args![this, value, immediate].to_vec()
            })
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa4e40_matches() {
            Diff::new(entry!(0x00aa_4e40, bstimer::fn_00aa4e40()))
                .family(&BS_CORE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
                .setup(|e, c| {
                    engine(e);
                    let mode = c.word(0);
                    e.mem.set_f32(
                        GLOBAL_TIME_MULTIPLIER_RATE,
                        if mode == 6 {
                            f32::from_bits(0xff80_9876)
                        } else {
                            0.1391
                        },
                    );
                    e.mem.set_f32(GLOBAL_TIME_MULTIPLIER, 1.125);
                    e.mem.set_f32(
                        GLOBAL_TIME_MULTIPLIER_TARGET,
                        [
                            2.0,
                            1.17,
                            0.3,
                            1.08,
                            1.125,
                            f32::from_bits(0x7f80_1234),
                            2.0,
                        ][mode as usize],
                    );
                    args![].to_vec()
                })
                .control_words(crate::ROUNDING_BY_THREAD)
                .run()
                .assert_same();
        }

        #[test]
        fn bs_timer_enable_matches() {
            Diff::new(entry!(0x00aa_5040, bstimer::bs_timer_enable(Ptr<BSTimer>)))
                .family(&BS_CORE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
                .setup(|e, c| {
                    engine(e);
                    let this: Ptr<BSTimer> = Ptr::new(e.mem.alloc(0x20));
                    e.set(this, BSTimer::cDisableCounter, c.word(0) as u8);
                    e.set(this, BSTimer::iLastTime, 100);
                    e.set(this, BSTimer::iFirstTime, 300);
                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod tests {
        use super::*;
        fn timer_engine(e: &mut Engine) {
            e.map(0x0101_2000, 0x1000);
            e.map(0x0101_6000, 0x1000);
            e.map(0x011a_c000, 0x1000);
            e.set_global(ZERO, 0.0f64);
            e.set_global(MILLISECONDS_TO_SECONDS, f64::from(0.001f32));
            e.set_global(GLOBAL_TIME_MULTIPLIER, 2.0f32);
        }

        // A 13 ms frame can land on the same Windows tick as its predecessor.
        // The original sleeps, but stores the timestamp sampled before Sleep.
        #[test]
        fn a_repeated_tick_adds_ten_ms_without_shortening_the_next_step() {
            for typed in [false, true] {
                let mut e = Engine::new_untyped_for_test();
                timer_engine(&mut e);
                for (_, name, function) in engine_core::units::platform::imports() {
                    match name {
                        "GetTickCount" => e.register(GET_TICK_COUNT_IMPORT, function),
                        "Sleep" => e.register(0x00fd_f104, function),
                        _ => {}
                    }
                }
                let timer: Ptr<BSTimer> = e.new_object();
                e.clock_ms = 1000;
                e.set(timer, BSTimer::iFirstTime, 1000);
                // Frame time, sampled tick relative to start, simulated step, sleep.
                for (frame, tick, step, sleep) in [
                    (13, 0, 10, 9),
                    (26, 15, 15, 0),
                    (39, 31, 16, 0),
                    (52, 46, 15, 0),
                    (65, 62, 16, 0),
                    (78, 62, 10, 9),
                    (91, 78, 16, 0),
                ] {
                    e.wait_clock_until_us((1000 + frame) * 1000);
                    let now = e.call(GET_TICK_COUNT_IMPORT, &[]).u32();
                    if typed {
                        bstimer::fn_00aa4ee0(&mut e, timer, now);
                    } else {
                        e.call(0x00aa_4ee0, &args![timer, now]);
                    }
                    assert_eq!(e.clock_now_us(), (1000 + frame + sleep) * 1000);
                    assert_eq!(e.get(timer, BSTimer::iLastTime), tick);
                    assert_eq!(e.get(timer, BSTimer::bZeroDelta), sleep != 0);
                    let seconds = step as f32 * 0.001;
                    assert_eq!(e.get(timer, BSTimer::fDeltaUnmodified), seconds);
                    assert_eq!(e.get(timer, BSTimer::fDelta), seconds * 2.0);
                }
            }
        }

        #[test]
        fn fn_00aa4ee0_matches() {
            Diff::new(entry!(0x00aa_4ee0, bstimer::fn_00aa4ee0(Ptr<BSTimer>, u32)))
                .family(&BS_CORE)
                .inputs(&[
                    engine_core::typed::diff::Input::Flag,
                    engine_core::typed::diff::Input::Of(&[0, 1, 9, 10, 11, 166, 167, 999]),
                    engine_core::typed::diff::Input::Of(&[
                        0,
                        0x3f00_0000,
                        0x4086_6666,
                        0x7f80_1234,
                        0xbf85_1743,
                    ]),
                ])
                .setup(|e, c| {
                    timer_engine(e);
                    e.register(0x00fd_f104, |e, _| {
                        e.set_global(MILLISECONDS_TO_SECONDS, f64::from(0.00177f32));
                        Ret::default()
                    });
                    let timer: Ptr<BSTimer> = e.new_object();
                    e.set(timer, BSTimer::cDisableCounter, c.word(0) as u8);
                    e.set(timer, BSTimer::fClamp, f32::from_bits(c.word(2)));
                    e.set(timer, BSTimer::fClampRemainder, 0.87315);
                    e.set(timer, BSTimer::fDelta, 5.0);
                    e.set(timer, BSTimer::iLastTime, 77);
                    args![timer, 77 + c.word(1)].to_vec()
                })
                .control_words(crate::ROUNDING_BY_THREAD)
                .run()
                .assert_same();
        }
    }
    mod la1_tests {
        use super::*;

        #[test]
        fn bs_timer_disable_matches() {
            Diff::new(entry!(0x00aa_50a0, bstimer::bs_timer_disable(Ptr<BSTimer>)))
                .family(&BS_CORE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 255])])
                .setup(|e, c| {
                    e.register(GET_TICK_COUNT_IMPORT, |_, _| 1000u32.into_ret());
                    let timer: Ptr<BSTimer> = e.new_object();
                    e.set(timer, BSTimer::cDisableCounter, c.word(0) as u8);
                    e.set(timer, BSTimer::iLastTime, 900);
                    e.set(timer, BSTimer::iFirstTime, 100);
                    args![timer].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod memorymanager_cases {
    use super::*;
    use engine_typed::bs_core::{memorymanager, BS_CORE};
    const CRT_FREE: u32 = 0x00ec_d291;
    const THREAD_SCRAP_HEAP_MAP: u32 = 0x114;
    const TLS_CONTEXT: u32 = 0x2b4;
    const ALLOCATE: u32 = 0x00aa_3e40;
    const DEALLOCATE: u32 = 0x00aa_4060;
    const MEMSET: u32 = 0x00ec_61c0;
    const MEMCPY: u32 = 0x00ec_44d0;
    const EMPTY_BASE_00483710: u32 = 0x0048_3710;
    const MEMORY_POOL_INIT_POOLS: u32 = 0x00aa_6840;
    const SPECIFY_MEMORY_LAYOUT: u32 = 0x0086_6e00;
    const SPECIFY_POOLS: u32 = 0x0086_6770;
    const MAP_STEP_00A0C850: u32 = 0x00a0_c850;
    const SCRAP_HEAP_DTOR_00AA5460: u32 = 0x00aa_5460;
    const MAP_CLEAR_00AE91F0: u32 = 0x00ae_91f0;
    const RELEASE_00AA5950: u32 = 0x00aa_5950;
    const RELEASE_POOLS_00AA68A0: u32 = 0x00aa_68a0;
    const MAP_DTOR_00AA4A60: u32 = 0x00aa_4a60;
    const REALLOC: u32 = 0x00ec_cf5d;
    const MALLOC: u32 = 0x00ec_d1c7;
    const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
    const MAP_GET_AT_00A1E380: u32 = 0x00a1_e380;
    const MAP_SET_AT_00AA4860: u32 = 0x00aa_4860;
    const SCRAP_HEAP_CTOR: u32 = 0x00aa_53f0;
    const HEAP_FOR_BLOCK_00AA45A0: u32 = 0x00aa_45a0;
    const HEAP_FOR_BLOCK_00AA4610: u32 = 0x00aa_4610;
    const MSIZE: u32 = 0x00ec_d31f;
    use memorymanager::MemoryManager;
    mod tests {
        use super::*;

        #[test]
        fn allocate_with_context_matches() {
            Diff::new(entry!(0x00aa_4030,memorymanager::allocate_with_context(Ptr, u32, u32, u32, u32) -> Ptr)).family(&BS_CORE).setup(|e,_|{


        e.register_double(0x00aa3e40, |_, _args| {

            0u32.into_ret()
        });
args![0x1234, 0x89, 3, 4, 5].to_vec()
}).run().assert_same();
        }
    }
    mod physics_step_tests {
        use super::*;

        #[test]
        fn fn_00aa42c0_matches() {
            Diff::new(entry!(
                0x00aa_42c0,
                memorymanager::fn_00aa42c0(Ptr, Ptr, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                e.register(CRT_FREE, |_, _| Ret::default());

                args![0x1111u32, 0x2222u32, 0x3333u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod b001_tests {
        use super::*;
        fn quiet(e: &mut Engine, callees: &[u32]) {
            for &callee in callees {
                e.register(callee, |_, a| a.first().copied().unwrap_or(0).into_ret());
            }
        }
        fn manager(e: &mut Engine) -> Ptr<MemoryManager> {
            let this = e.mem.alloc(0x140);
            e.mem.write(this, &[0; 0x140]);
            Ptr::new(this)
        }
        fn heap(e: &mut Engine, vtable: u32) -> u32 {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            object
        }
        fn map_pool(e: &mut Engine) {
            e.map(POOLS_BY_ADDRESS & !0xfff, 0x1000);
            let pool = e.mem.alloc(0x80);
            e.mem.write(pool, &[0; 0x80]);
            e.mem.set_u32(pool + 4, 0x0300_0000);
            e.mem.set_u32(pool + 0x50, 0x1000);
            e.mem.set_u32(pool + 0x40, 0x40);
            e.mem.set_u32(POOLS_BY_ADDRESS + 3 * 4, pool);
        }

        #[test]
        fn memory_manager_initialize_matches() {
            Diff::new(entry!(
                0x00aa_39c0,
                memorymanager::memory_manager_initialize(Ptr<MemoryManager>)
            ))
            .setup(|e, _| {
                quiet(
                    e,
                    &[
                        MEMORY_POOL_INIT_POOLS,
                        SPECIFY_MEMORY_LAYOUT,
                        SPECIFY_POOLS,
                        EMPTY_BASE_00483710,
                    ],
                );
                e.register(SPECIFY_POOLS, |_e, _a| Ret::default());
                let this = manager(e);
                let tls = e.tls();
                e.mem.set_u32(tls + TLS_CONTEXT, 9);

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa3a40_matches() {
            Diff::new(entry!(
                0x00aa_3a40,
                memorymanager::fn_00aa3a40(Ptr<MemoryManager>)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                quiet(
                    e,
                    &[
                        SCRAP_HEAP_DTOR_00AA5460,
                        DEALLOCATE,
                        MAP_CLEAR_00AE91F0,
                        RELEASE_00AA5950,
                        EMPTY_BASE_00483710,
                        RELEASE_POOLS_00AA68A0,
                        MEMSET,
                        MAP_DTOR_00AA4A60,
                        0x0050_0100,
                    ],
                );
                let this = manager(e);
                let map = this.addr() + THREAD_SCRAP_HEAP_MAP;
                // Three buckets, the second holding the first item; the double walks two items and
                // gives a null heap for the second.
                let buckets = e.mem.alloc(12);
                e.mem.write(buckets, &[0; 12]);
                if c.word(0) != 0 {
                    e.mem.set_u32(buckets + 4, 0x7100);
                }
                e.mem.set_u32(map + 4, 3);
                e.mem.set_u32(map + 8, buckets);
                e.register_double(MAP_STEP_00A0C850, |e, a| {
                    let position = e.mem.u32(a[1]);
                    let (next, value) = if position == 0x7100 {
                        (0x7200, 0x8000)
                    } else {
                        (0, 0)
                    };
                    e.mem.set_u32(a[1], next);
                    e.mem.set_u32(a[2], 0x1d);
                    e.mem.set_u32(a[3], value);
                    Ret::default()
                });
                let vtable = e.mem.alloc(4);
                e.mem.set_u32(vtable, 0x0050_0100);
                let (h1, h2) = (heap(e, vtable), heap(e, vtable));
                let heaps = e.mem.alloc(12);
                e.mem.set_u32(heaps, h1);
                e.mem.set_u32(heaps + 4, 0);
                e.mem.set_u32(heaps + 8, h2);
                if c.word(0) != 0 {
                    e.set(this, MemoryManager::ppHeaps, heaps);
                }
                if c.word(0) == 2 {
                    let replacement = e.mem.alloc(4);
                    e.mem.set_u32(replacement, h1);
                    e.register_double(0x0050_0100, move |e, a| {
                        if a[0] == h1 {
                            e.set(this, MemoryManager::ppHeaps, replacement);
                            e.set(this, MemoryManager::iNumHeaps, 1);
                        }
                        Ret::default()
                    });
                    let physical = e.mem.alloc(8);
                    e.mem.set_u32(physical + 4, h2);
                    e.set(this, MemoryManager::ppPhysicalHeaps, physical);
                    e.set(this, MemoryManager::iNumPhysicalHeaps, 2);
                }
                e.set(this, MemoryManager::iNumHeaps, 3);
                e.set(this, MemoryManager::bInitialized, 1);

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa3cc0_matches() {
            Diff::new(entry!(
                0x00aa_3cc0,
                memorymanager::fn_00aa3cc0(Ptr<MemoryManager>, u32, u32, u32)
            ))
            // A failed allocation still reads the pool's heap field at address four.
            .expect_stops(|c| c.word(0) == 3)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                let this = manager(e);
                e.set(this, MemoryManager::bAllowPoolUse, 7);
                let tls = e.tls();
                e.mem.set_u32(tls + TLS_CONTEXT, 5);

                let mode = c.word(0);
                e.register_double(ALLOCATE, move |e, a| {
                    assert_eq!(a[1], 0x80);
                    assert_eq!(e.mem.u32(tls + TLS_CONTEXT), 3);
                    assert_eq!(e.get(this, MemoryManager::bAllowPoolUse), 0);
                    if mode == 3 {
                        Ret::default()
                    } else {
                        e.mem.alloc(a[1]).into_ret()
                    }
                });
                e.register_double(0x00aa_66a0, move |e, a| {
                    if mode == 1 {
                        e.mem.set_u32(a[0] + 4, 0x03000000);
                    }
                    a[0].into_ret()
                });
                quiet(e, &[0x00aa_6800, DEALLOCATE]);
                args![
                    this,
                    if mode == 0 { 7u32 } else { 8 },
                    0x10000u32,
                    0x2000u32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa44c0_matches() {
            Diff::new(entry!(
                0x00aa_44c0,
                memorymanager::fn_00aa44c0(Ptr<MemoryManager>, u32) -> u32
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                map_pool(e);
                let this = manager(e);
                let mode = c.word(0);
                let pool = e.mem.u32(POOLS_BY_ADDRESS + 12);
                let block = match mode {
                    1 => {
                        e.mem.set_u32(pool + 4, 0x03000100);
                        0x03000010u32
                    }
                    2 => 0x03001000,
                    3 => 0x04000000,
                    _ => 0x03000fc0,
                };
                if mode == 1 || mode == 2 {
                    let vt = e.mem.alloc(0x28);
                    e.mem.set_u32(vt + 0x10, 0x00500100);
                    e.mem.set_u32(vt + 0x24, 0x00500200);
                    e.register(0x00500100, |_, _| true.into_ret());
                    e.register(0x00500200, |_, _| 0x88u32.into_ret());
                    let entry = heap(e, vt);
                    let array = e.mem.alloc(4);
                    e.mem.set_u32(array, entry);
                    if mode == 1 {
                        e.set(this, MemoryManager::ppHeaps, array);
                        e.set(this, MemoryManager::iNumHeaps, 1);
                    } else {
                        e.set(this, MemoryManager::ppPhysicalHeaps, array);
                        e.set(this, MemoryManager::iNumPhysicalHeaps, 1);
                    }
                }
                e.register(MSIZE, |_, _| 0x99u32.into_ret());
                args![this, block].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa4150_matches() {
            Diff::new(entry!(
                0x00aa_4150,
                memorymanager::fn_00aa4150(Ptr<MemoryManager>, u32, u32) -> u32
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 0x30, 0x80])])
            .setup(|e, c| {
                map_pool(e);
                let this = manager(e);
                quiet(e, &[MEMCPY, DEALLOCATE]);
                e.register(ALLOCATE, |_, _| 0x0400_0000u32.into_ret());
                e.register(REALLOC, |_, _| 0x0410_0000u32.into_ret());

                e.register(MSIZE, |_, _| Ret::default());
                let block = if c.word(0) == 0 {
                    0x04000004u32
                } else {
                    0x03000040
                };
                args![this, block, c.word(0).max(0x20)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa4290_matches() {
            Diff::new(entry!(0x00aa_4290,memorymanager::fn_00aa4290(Ptr, u32, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(MALLOC, |_, a| (a[0] + 0x1000).into_ret());

                    args![1u32, 0x20u32, 3u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn memory_manager_get_thread_scrap_heap_matches() {
            Diff::new(entry!(
                0x00aa_42e0,
                memorymanager::memory_manager_get_thread_scrap_heap(Ptr<MemoryManager>) -> Ptr
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                e.register(GET_CURRENT_THREAD_ID, |_, _| 0x1234u32.into_ret());
                let mode = c.word(0);
                let this = manager(e);
                let map = this.addr() + THREAD_SCRAP_HEAP_MAP;
                e.register_double(ALLOCATE, move |_, _| {
                    if mode == 1 {
                        Ret::default()
                    } else {
                        0x07000000u32.into_ret()
                    }
                });
                e.register(SCRAP_HEAP_CTOR, |_, a| (a[0] + 4).into_ret());
                e.register_double(MAP_GET_AT_00A1E380, move |e, a| {
                    assert_eq!(a[0], map);
                    if mode == 2 {
                        e.mem.set_u32(a[2], 0x08000000);
                    }
                    Ret::default()
                });
                e.register_double(MAP_SET_AT_00AA4860, move |_, a| {
                    assert_eq!(a, [map, 0x1234, if mode == 1 { 0 } else { 0x07000004 }]);
                    Ret::default()
                });

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aa3a10_matches() {
            Diff::new(entry!(0x00aa_3a10,memorymanager::fn_00aa3a10(Ptr) -> Ptr))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let thread = e.tls();
                    e.mem.set_u32(thread + TLS_CONTEXT, 7);
                    let this = e.mem.alloc(4);
                    e.mem.set_u32(this, 0xffff_ff00);
                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa41e0_matches() {
            Diff::new(entry!(0x00aa_41e0,memorymanager::fn_00aa41e0(Ptr, u32, u32) -> u32))
                .family(&BS_CORE)
                .setup(|_e, _| args![1u32, 2u32, 3u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa41f0_matches() {
            Diff::new(entry!(
                0x00aa_41f0,
                memorymanager::fn_00aa41f0(Ptr, u32, u32, u32)
            ))
            .family(&BS_CORE)
            .setup(|_e, _| args![1u32, 2u32, 3u32, 4u32].to_vec())
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa4200_matches() {
            Diff::new(entry!(
                0x00aa_4200,
                memorymanager::fn_00aa4200(Ptr<MemoryManager>, u32, u32, u32, u32, u32) -> u32
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 0x30, 0x80])])
            .setup(|e, c| {
                // No pool for the blocks; `00aa45a0` finds a heap whose slot 0x24 says 0x40 bytes
                // for 0x0300_0040, and none for other blocks.
                e.map(POOLS_BY_ADDRESS & !0xfff, 0x1000);
                let heap = e.mem.alloc(4);
                e.put_vtable(0x7000, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0x8024]);
                e.mem.set_u32(heap, 0x7000);
                e.register(0x8024, |_, _| 0x40u32.into_ret());
                e.register_double(HEAP_FOR_BLOCK_00AA45A0, move |_, a| {
                    if a[1] == 0x0300_0040 {
                        heap.into_ret()
                    } else {
                        0u32.into_ret()
                    }
                });
                e.register(HEAP_FOR_BLOCK_00AA4610, |_, _| Ret::default());

                for callee in [MEMCPY, DEALLOCATE] {
                    e.register(callee, |_, _| Ret::default());
                }
                e.register(ALLOCATE, |_, _| 0x0400_0000u32.into_ret());
                e.register(REALLOC, |_, _| 0x0410_0000u32.into_ret());
                let this = 0x0500_0000u32;

                e.register(MSIZE, |_, _| Ret::default());
                let block = if c.word(0) == 0 {
                    0x04000004u32
                } else {
                    0x03000040
                };
                args![this, block, c.word(0).max(0x20), 7u32, 8u32, 9u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod memorypool_cases {
    use super::*;
    use engine_typed::bs_core::memorypool;
    const LOCK: u32 = 0x0040_fbf0;
    const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
    const POOL_DESTRUCTOR: u32 = 0x00aa_6800;
    const SORT_FREE_LIST: u32 = 0x00aa_7260;
    const MEMSET: u32 = 0x00ec_61c0;
    const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
    const VIRTUAL_FREE: u32 = 0x00fd_f10c;
    const PAGE_BYTES: u32 = 0x1000;
    const PAGE_UNCOMMITTED: u16 = 0xffff;
    pub const POOLS_BY_SIZE: u32 = 0x011f_67b8;
    pub const POOLS_BY_ADDRESS: u32 = 0x011f_63b8;
    use memorypool::MemoryPool;
    mod tests {
        use super::*;
        fn pool_engine(e: &mut Engine) {
            e.register(LOCK, |e, a| {
                // Takes the lock as the owner (main thread 1).
                let count = e.mem.u32(a[0] + 4) + 1;
                e.mem.set_u32(a[0] + 4, count);
                e.mem.set_u32(a[0], 1);
                Ret::default()
            });
            e.register(VIRTUAL_ALLOC, |_, a| ret(a[0]));
            e.register(VIRTUAL_FREE, |_, _| ret(1));
            e.register(SORT_FREE_LIST, no_op);
            e.register(POOL_DESTRUCTOR, no_op);
            e.register(MEMORY_MANAGER_DEALLOCATE, no_op);
            e.register(MEMSET, no_op);
            e.map(0x011f_6000, 0x1000);
        }
        fn pool(e: &mut Engine, pages: u32, block_size: u32) -> Ptr<MemoryPool> {
            let p: Ptr<MemoryPool> = e.new_object();
            let heap = e.mem.alloc(pages * PAGE_BYTES + PAGE_BYTES);
            let heap = (heap + 0xfff) & !0xfff;
            e.set(p, MemoryPool::pHeap, heap);
            e.set(p, MemoryPool::iAlignedBlockSize, block_size);
            e.set(p, MemoryPool::iNumPages, pages);
            e.set(p, MemoryPool::iPoolSize, pages * PAGE_BYTES);
            let counts = e.mem.alloc(pages * 2);
            e.set(p, MemoryPool::pPageRefCount, counts);
            for i in 0..pages {
                e.mem.set_u16(counts + 2 * i, PAGE_UNCOMMITTED);
            }
            p
        }
        fn no_op(_: &mut Engine, _: &[u32]) -> Ret {
            Ret::default()
        }
        fn ret(eax: u32) -> Ret {
            Ret {
                eax,
                ..Ret::default()
            }
        }

        #[test]
        fn fn_00aa6610_matches() {
            Diff::new(entry!(
                0x00aa_6610,
                memorypool::fn_00aa6610(Ptr<MemoryPool>, u32, Ptr) -> bool
            ))
            .setup(|e, _| {
                pool_engine(e);
                let p = pool(e, 4, 0x40);
                let out = e.mem.alloc(4);

                args![p, 2u32, out].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa6650_matches() {
            Diff::new(entry!(
                0x00aa_6650,
                memorypool::fn_00aa6650(Ptr<MemoryPool>, u32, u32) -> bool
            ))
            .setup(|e, _| {
                pool_engine(e);

                args![0u32, 7u32, 0x0012_3000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn memory_pool_init_pools_matches() {
            Diff::new(entry!(0x00aa_6840, memorypool::memory_pool_init_pools()))
                .setup(|e, _| {
                    pool_engine(e);
                    e.mem.set_u32(POOLS_BY_SIZE, 5);
                    e.mem.set_u32(POOLS_BY_SIZE + 0x3fc, 5);
                    e.mem.set_u32(POOLS_BY_ADDRESS + 0x200, 5);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa68a0_matches() {
            Diff::new(entry!(0x00aa_68a0, memorypool::fn_00aa68a0()))
                .setup(|e, _| {
                    pool_engine(e);
                    e.mem.set_u32(POOLS_BY_SIZE + 8, 0x0050_0000);
                    e.mem.set_u32(POOLS_BY_SIZE + 0x40, 0x0060_0000);

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa6920_matches() {
            Diff::new(entry!(
                0x00aa_6920,
                memorypool::fn_00aa6920(Ptr<MemoryPool>, u32)
            ))
            .setup(|e, _| {
                pool_engine(e);
                args![0x0077_0000u32, 0x20u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa6950_matches() {
            Diff::new(entry!(0x00aa_6950, memorypool::fn_00aa6950(Ptr, u32)))
                .setup(|e, _| {
                    pool_engine(e);
                    e.call(0x00aa_6920, &args![0x0077_0000u32, 0x20u32]);

                    args![0u32, 0x23u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa6980_matches() {
            Diff::new(entry!(
                0x00aa_6980,
                memorypool::fn_00aa6980(Ptr<MemoryPool>)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0,
                0x0200_0000,
                0x0200_0001,
            ])])
            .setup(|e, c| {
                pool_engine(e);
                let p: Ptr<MemoryPool> = e.new_object();
                e.set(p, MemoryPool::pHeap, 0x2000_0000);
                e.set(p, MemoryPool::iAlignedBlockSize, 0x10);
                // 32 MiB + 1 byte: three entries.
                e.set(p, MemoryPool::iPoolSize, c.word(0));
                args![p].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa6a10_matches() {
            Diff::new(entry!(
                0x00aa_6a10,
                memorypool::fn_00aa6a10(Ptr<MemoryPool>)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0,
                0x0200_0000,
                0x0200_0001,
            ])])
            .setup(|e, c| {
                pool_engine(e);
                let p: Ptr<MemoryPool> = e.new_object();
                e.set(p, MemoryPool::pHeap, 0x2000_0000);
                e.set(p, MemoryPool::iAlignedBlockSize, 0x10);
                // 32 MiB + 1 byte: three entries.
                e.set(p, MemoryPool::iPoolSize, c.word(0));
                e.call(0x00aa_6980, &args![p]);

                args![p].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn memory_pool_allocate_matches() {
            Diff::new(entry!(
                0x00aa_6aa0,
                memorypool::memory_pool_allocate(Ptr<MemoryPool>, u32) -> u32
            ))
            .inputs(&[
                engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5]),
                engine_core::typed::diff::Input::Of(&[0, 1]),
            ])
            .setup(|e, c| {
                pool_engine(e);

                let p = pool(e, 2, if c.word(0) == 5 { 0x2000 } else { 0x400 });
                let counts = e.get(p, MemoryPool::pPageRefCount);
                match c.word(0) {
                    1 => {
                        e.mem.set_u16(counts, 4);
                        e.mem.set_u16(counts + 2, 4);
                    }
                    2 => e.register(VIRTUAL_ALLOC, no_op),
                    3 => {
                        e.call(0x00aa_6aa0, &args![p, 0x400u32]);
                    }
                    4 => e.set(p, MemoryPool::iHighCommitedPages, 2),
                    _ => {}
                }
                e.set(p, MemoryPool::uiLockCount, c.word(1));
                args![p, 0x400u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn memory_pool_free_matches() {
            Diff::new(entry!(
                0x00aa_6c70,
                memorypool::memory_pool_free(Ptr<MemoryPool>, u32)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, c| {
                pool_engine(e);
                let p = pool(e, 2, 0x800);
                let _heap = e.get(p, MemoryPool::pHeap);
                let a = e.call(0x00aa_6aa0, &args![p, 0u32]).u32();
                let _b = e.call(0x00aa_6aa0, &args![p, 0u32]).u32();

                args![p, if c.word(0) == 0 { 0 } else { a }].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa6d00_matches() {
            Diff::new(entry!(
                0x00aa_6d00,
                memorypool::fn_00aa6d00(Ptr<MemoryPool>, Ptr) -> Ptr
            ))
            .setup(|e, _| {
                pool_engine(e);
                let p: Ptr<MemoryPool> = e.new_object();
                e.set(p, MemoryPool::pDescription, 0x0101_0000);
                e.set(p, MemoryPool::iNumPages, 0x10);
                e.set(p, MemoryPool::iAlignedBlockSize, 0x100);
                e.set(p, MemoryPool::iPoolSize, 0x10000);
                e.set(p, MemoryPool::iNumCommittedPages, 3);
                e.set(p, MemoryPool::iHighCommitedPages, 7);
                e.set(p, MemoryPool::iNumFreeBlocks, 10);
                let result: Ptr = Ptr::new(e.mem.alloc(0x28));

                args![p, result].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa6db0_matches() {
            Diff::new(entry!(
                0x00aa_6db0,
                memorypool::fn_00aa6db0(Ptr<MemoryPool>) -> u32
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, c| {
                pool_engine(e);
                let p = pool(e, 3, 0x100);
                let counts = e.get(p, MemoryPool::pPageRefCount);
                e.mem.set_u16(counts, 0);
                if c.word(0) == 1 {
                    e.mem.set_u16(counts + 2, 1);
                    e.mem.set_u16(counts + 4, 2);
                }
                args![p].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn memory_pool_add_free_block_matches() {
            Diff::new(entry!(
                0x00aa_6e00,
                memorypool::memory_pool_add_free_block(Ptr<MemoryPool>, u32)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, c| {
                pool_engine(e);
                let p: Ptr<MemoryPool> = e.new_object();
                let a = e.mem.alloc(8);
                let b = e.mem.alloc(8);
                if c.word(0) == 1 {
                    e.set(p, MemoryPool::pFreeHead, b);
                }
                e.mem.set_u32(a, 0xdead);
                args![p, a].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa6e60_matches() {
            Diff::new(entry!(
                0x00aa_6e60,
                memorypool::fn_00aa6e60(Ptr<MemoryPool>, u32)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                pool_engine(e);
                let p: Ptr<MemoryPool> = e.new_object();
                let [a, b, c] = [e.mem.alloc(8), e.mem.alloc(8), e.mem.alloc(8)];
                for x in [c, b, a] {
                    e.call(0x00aa_6e00, &args![p, x]);
                }
                args![p, [a, b, c][case.word(0) as usize]].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa6eb0_matches() {
            Diff::new(entry!(
                0x00aa_6eb0,
                memorypool::fn_00aa6eb0(Ptr<MemoryPool>, u32, bool)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, c| {
                pool_engine(e);
                let p = pool(e, 2, 0x800);
                let heap = e.get(p, MemoryPool::pHeap);
                // Commit page 0 (two blocks) and page 1 by allocating three blocks
                // and freeing them all.
                let blocks: Vec<u32> = (0..3)
                    .map(|_| e.call(0x00aa_6aa0, &args![p, 0u32]).u32())
                    .collect();
                for b in &blocks {
                    e.call(0x00aa_6c70, &args![p, *b]);
                }
                // Lay the list out sorted: heap, heap+0x800, heap+0x1000, heap+0x1800.
                let sorted = [heap, heap + 0x800, heap + 0x1000, heap + 0x1800];
                for (i, b) in sorted.iter().enumerate() {
                    let prev = if i == 0 { 0 } else { sorted[i - 1] };
                    let next = sorted.get(i + 1).copied().unwrap_or(0);
                    e.mem.set_u32(*b, prev);
                    e.mem.set_u32(*b + 4, next);
                }
                e.set(p, MemoryPool::pFreeHead, heap);

                args![p, c.word(0), c.word(0) == 1].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn memory_pool_free_unused_pages_matches() {
            Diff::new(entry!(
                0x00aa_6f90,
                memorypool::memory_pool_free_unused_pages(Ptr<MemoryPool>)
            ))
            .setup(|e, _| {
                pool_engine(e);
                let p = pool(e, 3, 0x1000);
                let heap = e.get(p, MemoryPool::pHeap);
                let counts = e.get(p, MemoryPool::pPageRefCount);
                // Page 0 empty, page 1 in use, page 2 empty; one block per page.
                let pages = [heap, heap + 0x2000];
                e.mem.set_u32(pages[0], 0);
                e.mem.set_u32(pages[0] + 4, pages[1]);
                e.mem.set_u32(pages[1], pages[0]);
                e.mem.set_u32(pages[1] + 4, 0);
                e.set(p, MemoryPool::pFreeHead, heap);
                e.set(p, MemoryPool::iNumFreeBlocks, 2);
                e.set(p, MemoryPool::iNumCommittedPages, 3);
                e.mem.set_u16(counts, 0);
                e.mem.set_u16(counts + 2, 1);
                e.mem.set_u16(counts + 4, 0);

                args![p].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod oei_io_thread_cases {
    use super::*;
    use engine_typed::bs_core::oei_io_thread;
    const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
    const BS_THREAD_CONSTRUCTOR: u32 = 0x00aa_6360;
    const BS_THREAD_DESTRUCTOR: u32 = 0x00aa_63c0;
    const BS_THREAD_INITIALIZE: u32 = 0x00aa_6430;
    const BS_THREAD_SHUTDOWN: u32 = 0x00aa_64f0;
    const BS_THREAD_SET_THREAD_PROCESSOR: u32 = 0x00aa_6550;
    const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
    const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
    const FSEEK: u32 = 0x00ec_b65a;
    const FREAD: u32 = 0x00ec_b3a8;
    const FWRITE: u32 = 0x00ec_b086;
    const CREATE_SEMAPHORE_A: u32 = 0x00fd_f0b4;
    const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const CLOSE_HANDLE: u32 = 0x00fd_f07c;
    pub const IO_THREAD: u32 = 0x011f_6bf0;
    pub const REQUEST_SEMAPHORE: u32 = 0x011f_6bf4;
    pub const SHUTDOWN_SEMAPHORE: u32 = 0x011f_6bf8;
    pub const LIST_LOCK: u32 = 0x011f_6bfc;
    pub const REQUEST_LIST: u32 = 0x011f_6c00;
    pub const SEMAPHORE_LIST: u32 = 0x011f_6c04;
    pub const SEMAPHORE_ARRAY: u32 = 0x011f_6c08;
    const REQUEST_LIST_VTABLE: u32 = 0x010a_2990;
    const SEMAPHORE_LIST_VTABLE: u32 = 0x010a_2960;
    const IO_THREAD_VTABLE: u32 = 0x010a_29c0;
    const REQUEST_SEEK: u32 = 1;
    const REQUEST_READ: u32 = 2;
    const REQUEST_WRITE: u32 = 3;
    const REQUEST_QUIT: u32 = 4;
    use oei_io_thread::BSListBase;
    use oei_io_thread::IoRequest;
    mod tests {
        use super::*;
        fn ret(eax: u32) -> Ret {
            Ret {
                eax,
                ..Ret::default()
            }
        }
        fn io_engine(e: &mut Engine) {
            for addr in [
                INITIALIZE_CRITICAL_SECTION,
                DELETE_CRITICAL_SECTION,
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                WAIT_FOR_SINGLE_OBJECT,
                RELEASE_SEMAPHORE,
                CLOSE_HANDLE,
                BS_THREAD_CONSTRUCTOR,
                BS_THREAD_DESTRUCTOR,
                BS_THREAD_INITIALIZE,
                BS_THREAD_SHUTDOWN,
                BS_THREAD_SET_THREAD_PROCESSOR,
                VECTOR_CONSTRUCTOR_ITERATOR,
                VECTOR_DESTRUCTOR_ITERATOR,
                DELETE_ITEM,
                MEMORY_MANAGER_DEALLOCATE,
            ] {
                e.register(addr, no_op);
            }
            e.register(INTERLOCKED_INCREMENT, interlocked_increment);
            e.register(INTERLOCKED_DECREMENT, interlocked_decrement);
            e.register(CREATE_SEMAPHORE_A, |_, a| ret(0x5000 + a[2]));
            e.register(FSEEK, |_, _| ret(0));
            e.register(FREAD, |_, a| ret(a[2]));
            e.register(FWRITE, |_, a| ret(a[2] / 2));
            e.map(0x011f_6000, 0x1000);
            for vtable in [REQUEST_LIST_VTABLE, SEMAPHORE_LIST_VTABLE] {
                e.put_vtable(vtable, &[0x00aa_0001, 0x00aa_8b00, DELETE_ITEM]);
            }
            e.put_vtable(IO_THREAD_VTABLE, &[0x00aa_0002, 0x00aa_8430]);
            e.register(0x00aa_0001, no_op);
            e.register(0x00aa_0002, no_op);
        }
        fn new_list(e: &mut Engine, vtable: u32) -> Ptr<BSListBase> {
            let list: Ptr<BSListBase> = e.new_object();
            e.mem.set_u32(list.addr(), vtable);
            list
        }
        fn item(e: &mut Engine, element: u32) -> u32 {
            let item = e.mem.alloc(0xc);
            e.mem.set_u32(item + 8, element);
            item
        }
        fn set_up_globals(e: &mut Engine) {
            for global in [REQUEST_SEMAPHORE, SHUTDOWN_SEMAPHORE] {
                let s = e.mem.alloc(0xc);
                e.mem.set_u32(s + 4, 0x6000 + global);
                e.set_global(global, s);
            }
            let section = e.mem.alloc(0x18);
            e.set_global(LIST_LOCK, section);
            let requests = new_list(e, REQUEST_LIST_VTABLE);
            e.set_global(REQUEST_LIST, requests.addr());
            let semaphores = new_list(e, SEMAPHORE_LIST_VTABLE);
            e.set_global(SEMAPHORE_LIST, semaphores.addr());
        }
        fn request(
            e: &mut Engine,
            kind: u32,
            file: u32,
            memory: u32,
            size: u32,
            whence: u32,
        ) -> u32 {
            let r: Ptr<IoRequest> = e.new_object();
            e.set(r, IoRequest::m_eType, kind);
            e.set(r, IoRequest::m_pFile, file);
            e.set(r, IoRequest::m_pMemory, memory);
            e.set(r, IoRequest::m_uiSize, size);
            e.set(r, IoRequest::m_eWhence, whence);
            r.addr()
        }
        fn run_requests_inline(e: &mut Engine) {
            e.register(RELEASE_SEMAPHORE, |e, _| {
                let list = Ptr::new(e.global::<u32>(REQUEST_LIST));
                if e.get(list, BSListBase::m_uiCount) != 0 {
                    let request = e.call(0x00aa_8a80, &args![list]).u32();
                    e.mem.set_u32(request + 0x18, 0x55);
                    // Records the request's first six words where the test
                    // reads them.
                    for i in 0..6 {
                        let word = e.mem.u32(request + 4 * i);
                        e.mem.set_u32(SEEN + 4 * i, word);
                    }
                }
                Ret::default()
            });
        }
        fn with_one_wait_semaphore(e: &mut Engine) -> u32 {
            set_up_globals(e);
            let semaphores: Ptr<BSListBase> = Ptr::new(e.global::<u32>(SEMAPHORE_LIST));
            let wait = e.mem.alloc(0xc);
            e.mem.set_u32(wait + 4, 0x8888);
            let i = item(e, wait);
            e.call(0x00aa_8c40, &args![semaphores, i]);
            wait
        }
        const DELETE_ITEM: u32 = 0x00aa_4b20;
        const SEEN: u32 = 0x011f_6f00;

        fn no_op(_: &mut Engine, _: &[u32]) -> Ret {
            Ret::default()
        }
        fn interlocked_increment(e: &mut Engine, a: &[u32]) -> Ret {
            let v = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], v);
            ret(v)
        }
        fn interlocked_decrement(e: &mut Engine, a: &[u32]) -> Ret {
            let v = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], v);
            ret(v)
        }

        #[test]
        fn oei_io_initialize_matches() {
            Diff::new(entry!(0x00aa_7eb0, oei_io_thread::oei_io_initialize()))
                .inputs(&[engine_core::typed::diff::Input::Of(&[
                    0, 1, 2, 3, 4, 5, 6, 7,
                ])])
                .setup(|e, c| {
                    io_engine(e);
                    let fail = c.word(0);
                    let mut ordinal = 0;
                    e.register_double(0x00aa_3e40, move |e, a| {
                        if ordinal < 6 || a[1] == 0x30 {
                            ordinal += 1;
                            if ordinal == fail {
                                return ret(0);
                            }
                        }
                        ret(e.mem.alloc(a[1]))
                    });
                    if fail == 5 {
                        // The caller still submits every entry to the missing list.
                        e.register(0x00aa_8a40, |_, a| {
                            assert_eq!(a[0], 0);
                            Ret::default()
                        });
                    }

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa81d0_matches() {
            Diff::new(entry!(0x00aa_81d0, oei_io_thread::fn_00aa81d0()))
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
                .setup(|e, c| {
                    io_engine(e);
                    set_up_globals(e);
                    let thread = e.mem.alloc(0x30);
                    e.mem.set_u32(thread, IO_THREAD_VTABLE);
                    e.set_global(IO_THREAD, thread);
                    let block = e.mem.alloc(0x184);
                    e.mem.set_u32(block, 0x20);
                    e.set_global(SEMAPHORE_ARRAY, block + 4);
                    e.register(WAIT_FOR_SINGLE_OBJECT, |e, _| {
                        let list = e.global::<u32>(REQUEST_LIST);
                        let node = e.mem.u32(list + 4);
                        let request = e.mem.u32(node + 8);
                        e.with_stack(0x1c, |e, tmp| {
                            e.mem.set_u32(tmp.addr() + 4, 0xdead);
                            assert_eq!(e.mem.u32(request + 4), REQUEST_QUIT);
                        });
                        Ret::default()
                    });
                    if c.word(0) == 1 {
                        e.register(BS_THREAD_SHUTDOWN, |e, _| {
                            for slot in [
                                IO_THREAD,
                                SEMAPHORE_ARRAY,
                                SEMAPHORE_LIST,
                                REQUEST_LIST,
                                LIST_LOCK,
                                SHUTDOWN_SEMAPHORE,
                                REQUEST_SEMAPHORE,
                            ] {
                                e.set_global(slot, 0u32);
                            }
                            Ret::default()
                        });
                    }

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8410_matches() {
            Diff::new(entry!(0x00aa_8410,oei_io_thread::fn_00aa8410(Ptr) -> Ptr))
                .setup(|e, _| {
                    io_engine(e);
                    let thread: Ptr = Ptr::new(e.mem.alloc(0x30));

                    args![thread].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn oei_io_io_thread_thread_proc_matches() {
            Diff::new(entry!(0x00aa_8430,oei_io_thread::oei_io_io_thread_thread_proc(Ptr) -> u32))
                .setup(|e, _| {
                    io_engine(e);
                    set_up_globals(e);
                    let requests: Ptr<BSListBase> = Ptr::new(e.global::<u32>(REQUEST_LIST));
                    let wait = e.mem.alloc(0xc);
                    e.mem.set_u32(wait + 4, 0x7777);
                    let seek = request(e, REQUEST_SEEK, 0x100, 0, 0x40, 2);
                    let read = request(e, REQUEST_READ, 0x100, 0x2000, 0x30, 0);
                    e.set(Ptr::<IoRequest>::new(read), IoRequest::m_wait_handle, wait);
                    let write = request(e, REQUEST_WRITE, 0x100, 0x3000, 0x20, 0);
                    let other = request(e, 9, 0, 0, 0, 0);
                    let quit = request(e, REQUEST_QUIT, 0, 0, 0, 0);
                    let after = request(e, REQUEST_READ, 0, 0, 0, 0);
                    for r in [seek, read, write, other, quit, after] {
                        let i = item(e, r);
                        e.call(0x00aa_8b80, &args![requests, i]);
                    }
                    e.register(FSEEK, |_, _| ret(0xffff_ffff));
                    let thread = e.mem.alloc(0x30);

                    args![thread].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa85c0_matches() {
            Diff::new(entry!(0x00aa_85c0,oei_io_thread::fn_00aa85c0(u32, u32, u32) -> u32))
                .setup(|e, _| {
                    io_engine(e);
                    run_requests_inline(e);
                    let _wait = with_one_wait_semaphore(e);
                    args![0x100u32, 0x40u32, 2u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8610_matches() {
            Diff::new(entry!(0x00aa_8610,oei_io_thread::fn_00aa8610(u32, u32, u32, u32) -> u32))
                .setup(|e, _| {
                    io_engine(e);
                    run_requests_inline(e);
                    let _wait = with_one_wait_semaphore(e);
                    // (file, type, whence, memory, size, wait) as the thread saw them.

                    let _seen: Vec<u32> = (0..6).map(|i| e.mem.u32(SEEN + 4 * i)).collect();

                    args![0x2000u32, 9u32, 0x30u32, 0x100u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8660_matches() {
            Diff::new(entry!(0x00aa_8660,oei_io_thread::fn_00aa8660(u32, u32, u32, u32) -> u32))
                .setup(|e, _| {
                    io_engine(e);
                    run_requests_inline(e);
                    let _wait = with_one_wait_semaphore(e);
                    // (file, type, whence, memory, size, wait) as the thread saw them.

                    let _seen: Vec<u32> = (0..6).map(|i| e.mem.u32(SEEN + 4 * i)).collect();

                    let _seen: Vec<u32> = (0..6).map(|i| e.mem.u32(SEEN + 4 * i)).collect();

                    args![0x3000u32, 9u32, 0x20u32, 0x100u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8b80_matches() {
            Diff::new(entry!(
                0x00aa_8b80,
                oei_io_thread::fn_00aa8b80(Ptr<BSListBase>, u32)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, c| {
                io_engine(e);
                set_up_globals(e);
                let requests: Ptr<BSListBase> = Ptr::new(e.global::<u32>(REQUEST_LIST));
                let _request_semaphore = e.global::<u32>(REQUEST_SEMAPHORE);
                if c.word(0) != 0 {
                    let other = item(e, 0x2222);
                    e.call(0x00aa_8c40, &args![requests, other]);
                }
                let first = item(e, 0x1111);
                args![requests, first].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa86b0_matches() {
            Diff::new(entry!(0x00aa_86b0, oei_io_thread::fn_00aa86b0(Ptr)))
                .setup(|e, _| {
                    io_engine(e);
                    set_up_globals(e);
                    let requests: Ptr<BSListBase> = Ptr::new(e.global::<u32>(REQUEST_LIST));
                    let _request_semaphore = e.global::<u32>(REQUEST_SEMAPHORE);
                    let first = item(e, 0x1111);
                    e.call(0x00aa_8b80, &args![requests, first]);

                    args![0x2222u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8740_matches() {
            Diff::new(entry!(0x00aa_8740, oei_io_thread::fn_00aa8740(Ptr)))
                .setup(|e, _| {
                    io_engine(e);
                    let _wait = with_one_wait_semaphore(e);
                    let _requests: Ptr<BSListBase> = Ptr::new(e.global::<u32>(REQUEST_LIST));
                    let r = request(e, REQUEST_READ, 0, 0, 0, 0);

                    args![r].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8850_matches() {
            Diff::new(entry!(0x00aa_8850,oei_io_thread::fn_00aa8850(Ptr, u32) -> Ptr))
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
                .setup(|e, c| {
                    io_engine(e);
                    let block = e.mem.alloc(0x184);
                    e.mem.set_u32(block, 0x20);

                    args![block + 4, c.word(0)].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa89d0_matches() {
            Diff::new(entry!(0x00aa_89d0,oei_io_thread::fn_00aa89d0(Ptr, u32) -> Ptr))
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
                .setup(|e, c| {
                    io_engine(e);
                    let thread = e.mem.alloc(0x30);

                    args![thread, c.word(0)].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8a00_matches() {
            Diff::new(entry!(0x00aa_8a00, oei_io_thread::fn_00aa8a00(Ptr)))
                .setup(|e, _| {
                    io_engine(e);
                    let list = e.mem.alloc(0x10);
                    args![list].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8a20_matches() {
            Diff::new(entry!(0x00aa_8a20, oei_io_thread::fn_00aa8a20(Ptr)))
                .setup(|e, _| {
                    io_engine(e);
                    let list = e.mem.alloc(0x10);
                    e.call(0x00aa_8a00, &args![list]);

                    args![list].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8a80_matches() {
            Diff::new(entry!(
                0x00aa_8a80,
                oei_io_thread::fn_00aa8a80(Ptr<BSListBase>) -> u32
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, c| {
                io_engine(e);
                let list = new_list(e, REQUEST_LIST_VTABLE);
                let a = item(e, 0xa);
                let b = item(e, 0xb);
                e.call(0x00aa_8b80, &args![list, a]);
                if c.word(0) != 0 {
                    e.call(0x00aa_8b80, &args![list, b]);
                }

                args![list].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa8b00_matches() {
            Diff::new(entry!(0x00aa_8b00,oei_io_thread::fn_00aa8b00(Ptr) -> u32))
                .setup(|e, _| {
                    io_engine(e);

                    args![0u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8c40_matches() {
            Diff::new(entry!(
                0x00aa_8c40,
                oei_io_thread::fn_00aa8c40(Ptr<BSListBase>, u32)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, c| {
                io_engine(e);
                let list = new_list(e, REQUEST_LIST_VTABLE);
                let a = item(e, 1);
                let b = item(e, 2);
                if c.word(0) != 0 {
                    e.call(0x00aa_8b80, &args![list, a]);
                    e.call(0x00aa_8b80, &args![list, b]);
                }
                let c = item(e, 3);
                args![list, c].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_list_base_io_request_remove_all_matches() {
            Diff::new(entry!(
                0x00aa_8be0,
                oei_io_thread::bs_list_base_io_request_remove_all(Ptr<BSListBase>)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 3])])
            .setup(|e, c| {
                io_engine(e);
                let list = new_list(e, SEMAPHORE_LIST_VTABLE);
                let items: Vec<u32> = (0..c.word(0)).map(|i| item(e, i)).collect();
                for i in &items {
                    e.call(0x00aa_8b80, &args![list, *i]);
                }

                args![list].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod heap_visits_cases {
    use super::*;
    use engine_typed::bs_core::{heap_visits, BS_CORE};
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const HEAP_BY_INDEX: u32 = 0x00aa_46a0;
    const CHECK_ALL_POOLS: u32 = 0x00aa_7370;
    const COUNTER: u32 = 0x011f_6234;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    mod tests {
        use super::*;
        fn heap_engine(e: &mut Engine) {
            e.register(HEAP_BY_INDEX, |_, a| (0x0400_0000 + a[1] * 0x10).into_ret());
            e.register(CHECK_ALL_POOLS, |_, _| Ret::default());
            e.map(0x0400_0000, 0x1000);
            for n in 0..16 {
                e.mem.set_u32(0x0400_0000 + n * 0x10, HEAP_VTABLE);
            }
            let mut slots = vec![0u32; 12];
            slots[5] = SLOT_14;
            slots[11] = SLOT_2C;
            e.put_vtable(HEAP_VTABLE, &slots);
            e.register(SLOT_14, |_, _| Ret::default());
            e.register(SLOT_2C, |_, _| Ret::default());
            e.call_log = Some(vec![]);
        }
        const HEAP_VTABLE: u32 = 0x0300_0000;
        const SLOT_14: u32 = 0x0300_1000;
        const SLOT_2C: u32 = 0x0300_1100;

        #[test]
        fn fn_00aa43a0_matches() {
            Diff::new(entry!(0x00aa_43a0, heap_visits::fn_00aa43a0(Ptr, u32)))
                .setup(|e, _| {
                    heap_engine(e);
                    let m: Ptr = Ptr::new(e.mem.alloc(0x10));
                    e.mem.set_u16(m.addr() + 2, 2);
                    e.mem.set_u16(m.addr() + 4, 1);
                    args![m, 0u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4400_matches() {
            Diff::new(entry!(0x00aa_4400, heap_visits::fn_00aa4400()))
                .setup(|e, _| {
                    heap_engine(e);
                    e.map(0x011f_6000, 0x1000);
                    e.set_global(MEMORY_MANAGER + 2, 1u16);
                    e.set_global(MEMORY_MANAGER + 4, 1u16);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4460_matches() {
            Diff::new(entry!(0x00aa_4460, heap_visits::fn_00aa4460()))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(INTERLOCKED_INCREMENT, |_, _| Ret::default());
                    e.register(INTERLOCKED_DECREMENT, |_, _| Ret::default());

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4470_matches() {
            Diff::new(entry!(0x00aa_4470, heap_visits::fn_00aa4470()))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(INTERLOCKED_INCREMENT, |_, _| Ret::default());
                    e.register(INTERLOCKED_DECREMENT, |_, _| Ret::default());

                    e.call(0x00aa4460, &[]);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4490_matches() {
            Diff::new(entry!(0x00aa_4490,heap_visits::fn_00aa4490() -> bool))
                .family(&BS_CORE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 0x80000000])])
                .setup(|e, c| {
                    e.map(0x011f_6000, 0x1000);
                    e.set_global(COUNTER, c.word(0));
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4480_matches() {
            Diff::new(entry!(0x00aa_4480, heap_visits::fn_00aa4480(u8)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(0x011f_6000, 0x1000);

                    e.set_global(COUNTER, 0x8000_0000u32);

                    args![0x123u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa44b0_matches() {
            Diff::new(entry!(0x00aa_44b0,heap_visits::fn_00aa44b0() -> u8))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(0x011f_6000, 0x1000);

                    e.set_global(COUNTER, 0x8000_0000u32);

                    e.call(0x00aa4480, &args![0x123u32]);

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod heap_lookup_cases {
    use super::*;
    use engine_typed::bs_core::{heap_lookup, BS_CORE};
    const HEAP_COUNT: u32 = 0x02;
    const SECOND_HEAP_COUNT: u32 = 0x04;
    const HEAPS: u32 = 0x08;
    const SECOND_HEAPS: u32 = 0x124;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMSET: u32 = 0x00ec_61c0;
    use heap_lookup::ScrapHeapMap;
    mod tests {
        use super::*;
        fn manager(e: &mut Engine, first: u16, second: u16) -> Ptr {
            let m = Ptr::new(e.mem.alloc(0x130));
            e.mem.set_u16(m.addr() + HEAP_COUNT, first);
            e.mem.set_u16(m.addr() + SECOND_HEAP_COUNT, second);
            e.map(0x0400_0000, 0x1000);
            let a = e.mem.alloc(4 * first as u32 + 4);
            let b = e.mem.alloc(4 * second as u32 + 4);
            e.mem.set_u32(m.addr() + HEAPS, a);
            e.mem.set_u32(m.addr() + SECOND_HEAPS, b);
            for n in 0..(first as u32 + second as u32) {
                let heap = 0x0400_0000 + n * 0x10;
                e.mem.set_u32(heap, HEAP_VTABLE);
                e.mem.set_u32(heap + 4, n);
                let slot = if n < first as u32 {
                    a + 4 * n
                } else {
                    b + 4 * (n - first as u32)
                };
                e.mem.set_u32(slot, heap);
            }
            let mut slots = vec![0u32; 8];
            slots[4] = IN_HEAP;
            slots[6] = STATS;
            e.put_vtable(HEAP_VTABLE, &slots);
            e.register(IN_HEAP, |e, a| (e.mem.u32(a[0] + 4) == a[1]).into_ret());
            e.register(STATS, |_, _| Ret::default());
            m
        }
        const HEAP_VTABLE: u32 = 0x0300_0000;
        const IN_HEAP: u32 = 0x0300_1000;
        const STATS: u32 = 0x0300_1100;

        #[test]
        fn fn_00aa45a0_matches() {
            Diff::new(entry!(0x00aa_45a0,heap_lookup::fn_00aa45a0(Ptr, u32) -> Ptr))
                .family(&BS_CORE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[
                    0,
                    1,
                    2,
                    3,
                    4,
                    5,
                    u32::MAX,
                ])])
                .setup(|e, c| {
                    let m = manager(e, 3, 2);
                    args![m, c.word(0)].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4610_matches() {
            Diff::new(entry!(0x00aa_4610,heap_lookup::fn_00aa4610(Ptr, u32) -> Ptr))
                .family(&BS_CORE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[
                    0,
                    1,
                    2,
                    3,
                    4,
                    5,
                    u32::MAX,
                ])])
                .setup(|e, c| {
                    let m = manager(e, 3, 2);
                    if c.word(0) == 3 {
                        e.register_double(IN_HEAP, move |e, _| {
                            let second = e.mem.u32(m.addr() + SECOND_HEAPS);
                            e.mem.set_u32(second, 0x0400_0040);
                            true.into_ret()
                        });
                    }
                    args![m, c.word(0)].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa46a0_matches() {
            Diff::new(entry!(0x00aa_46a0,heap_lookup::fn_00aa46a0(Ptr, u32) -> Ptr))
                .family(&BS_CORE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[
                    0,
                    1,
                    2,
                    3,
                    4,
                    5,
                    u32::MAX,
                ])])
                .setup(|e, c| {
                    let m = manager(e, 3, 2);
                    args![m, c.word(0)].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4710_matches() {
            Diff::new(entry!(0x00aa_4710,heap_lookup::fn_00aa4710(Ptr, u32, u8, u32) -> bool))
                .family(&BS_CORE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[
                    0,
                    1,
                    2,
                    3,
                    4,
                    5,
                    u32::MAX,
                ])])
                .setup(|e, c| {
                    let m = manager(e, 3, 2);

                    args![m, c.word(0), 0x1FFu32, 0xABCu32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4760_matches() {
            Diff::new(entry!(0x00aa_4760,heap_lookup::fn_00aa4760(Ptr, u32, u8, u32) -> bool))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let m = manager(e, 3, 2);

                    args![m, 1u32, 0u32, 7u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4790_matches() {
            Diff::new(entry!(0x00aa_4790,heap_lookup::fn_00aa4790(Ptr, u32, u8, u32) -> bool))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let m = manager(e, 3, 2);

                    args![m, 0u32, 1u32, 8u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa47c0_matches() {
            Diff::new(entry!(0x00aa_47c0,heap_lookup::fn_00aa47c0(Ptr, u32, u32) -> u32))
                .family(&BS_CORE)
                .setup(|_e, _| args![0u32, 1u32, 2u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa47e0_matches() {
            Diff::new(entry!(
                0x00aa_47e0,
                heap_lookup::fn_00aa47e0(Ptr<ScrapHeapMap>, u32) -> Ptr<ScrapHeapMap>
            ))
            .family(&BS_CORE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 37])])
            .setup(|e, c| {
                e.register(MEMORY_MANAGER_ALLOCATE, |_, _| 0x0500_0000u32.into_ret());
                e.register(MEMSET, |_, _| Ret::default());

                let map: Ptr<ScrapHeapMap> = e.new_object();
                e.set(map, ScrapHeapMap::m_uiCount, 9);
                args![map, c.word(0)].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod lists {
    use super::*;
    use engine_core::typed::diff::{Case, Input};
    use engine_typed::bs_core::{
        oei_io_thread::{self, BSListBase},
        BS_CORE,
    };
    #[test]
    fn add_element() {
        Diff::new(entry!(
            0x00aa_8a40,
            oei_io_thread::fn_00aa8a40(Ptr<BSListBase>, Ptr)
        ))
        .family(&BS_CORE)
        .setup(|e, _| {
            let p = e.new_object::<BSListBase>().addr();
            e.put_vtable(0x0090_0000, &[0, 0x0050_0004]);
            e.mem.set_u32(p, 0x0090_0000);
            e.register(0x0050_0004, |e, _| e.mem.alloc(12).into_ret());
            let element = e.mem.alloc(4);
            e.mem.set_u32(element, 0x1234);
            vec![p, element]
        })
        .run()
        .assert_same();
    }
    fn empty(e: &mut Engine, c: &Case) -> Vec<u32> {
        e.register_double(0x00aa_4060, |_, _| Ret::default());
        vec![e.mem.alloc(32), c.word(0)]
    }
    #[test]
    fn delete_empty_lists() {
        Diff::new(entry!(0x00aa_88d0,oei_io_thread::bs_pointer_list_base_io_request_scalar_deleting_destructor(Ptr,u32)->Ptr)).family(&BS_CORE).inputs(&[Input::Flag]).setup(empty).run().assert_same();
        Diff::new(entry!(0x00aa_8950,oei_io_thread::bs_list_bs_semaphore_scalar_deleting_destructor(Ptr,u32)->Ptr)).family(&BS_CORE).inputs(&[Input::Flag]).setup(empty).run().assert_same();
        Diff::new(entry!(0x00aa_8b20,oei_io_thread::bs_list_base_io_request_scalar_deleting_destructor(Ptr,u32)->Ptr)).family(&BS_CORE).inputs(&[Input::Flag]).setup(empty).run().assert_same();
        Diff::new(entry!(0x00aa_8b50,oei_io_thread::fn_00aa8b50(Ptr,u32)->Ptr))
            .family(&BS_CORE)
            .inputs(&[Input::Flag])
            .setup(empty)
            .run()
            .assert_same();
    }
}
