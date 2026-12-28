//! Exercise CRT allocation by address, checking block contents, sizes and calls on failure.

// Keep the HeapAlloc double's direct malloc call inside a test module for the source scans.
#[cfg(test)]
mod cases {
    use super::super::super::runtime_support_tests::{calls_to, engine, freed};
    use super::super::super::{errno_value, ERRNO_FALLBACK, GETPTD_NOEXIT};
    use super::super::*;

    #[test]
    fn malloc_and_calloc_report_requested_sizes_and_clear_reused_bytes() {
        let mut e = engine();
        for (size, expected) in [(0, 1), (13, 13)] {
            let p = e.call(0x00ed_0cdf, &[size]).u32();
            assert_ne!(p, 0);
            assert_eq!(e.call(0x00ec_d31f, &[p]).u32(), expected);
        }
        let dirty = e.call(0x00ed_0cdf, &[15]).u32();
        e.mem.write(dirty, &[0xab; 15]);
        e.call(0x00ec_d291, &[dirty]);
        for (count, size, expected) in [(3, 5, 15), (0, 7, 1), (7, 0, 1)] {
            let p = e.call(0x00ed_0d24, &[count, size]).u32();
            assert_ne!(p, 0);
            assert_eq!(e.call(0x00ec_d31f, &[p]).u32(), expected);
            assert_eq!(e.mem.bytes(p, expected), vec![0; expected as usize]);
        }
    }

    #[test]
    #[should_panic(expected = "heap exhausted allocating 4294967295 bytes")]
    fn calloc_saturates_an_overflowing_product() {
        engine().call(0x00ed_0d24, &[0x8000_0000, 2]);
    }

    #[test]
    #[should_panic(expected = "which is not a live heap block")]
    fn free_notifies_once_before_forgetting_a_live_block() {
        let mut e = engine();
        const SEEN: u32 = 0x0107_2000;
        e.free_hook = Some(|e, p| {
            assert_eq!(e.mem.asked_size(p), Some(13));
            assert_eq!(e.mem.u8(p + 12), 0xab);
            e.mem.set_u32(SEEN, e.mem.u32(SEEN) + 1);
            e.mem.set_u32(SEEN + 4, p);
        });
        e.call(0x00ec_d291, &[0]);
        assert_eq!(e.mem.u32(SEEN), 0);
        let p = e.call(0x00ed_0cdf, &[13]).u32();
        e.mem.set_u8(p + 12, 0xab);
        e.call(0x00ec_d291, &[p]);
        assert_eq!(e.mem.u32(SEEN), 1);
        assert_eq!(e.mem.u32(SEEN + 4), p);
        assert_eq!(e.mem.asked_size(p), None);
        assert!(freed(&e, p));
        e.free_hook = None;
        e.call(0x00ec_d291, &[p]);
    }

    #[test]
    fn msize_sets_fallback_errno_before_reporting_the_invalid_parameter() {
        let mut e = engine();
        e.register(0x00ec_7c30, |e, _| {
            assert_eq!(e.mem.u32(ERRNO_FALLBACK), 0x16);
            Ret::default()
        });
        e.call_log = Some(vec![]);
        assert_eq!(e.call(0x00ec_d31f, &[0]).u32(), u32::MAX);
        assert_eq!(calls_to(&e, 0x00ec_7c30), [vec![0; 5]]);
        assert_eq!(calls_to(&e, ERRNO), [Vec::<u32>::new()]);
    }

    #[test]
    #[should_panic(expected = "_msize of ")]
    fn msize_rejects_a_block_without_a_requested_size() {
        let mut e = engine();
        let p = e.mem.alloc(8);
        e.call(0x00ec_d31f, &[p]);
    }

    #[test]
    #[should_panic(expected = "realloc of ")]
    fn realloc_rejects_a_block_without_a_requested_size() {
        let mut e = engine();
        let p = e.mem.alloc(8);
        e.call(0x00ec_cf5d, &[p, 4]);
    }

    #[test]
    fn realloc_checks_null_before_zero_and_honors_both_replacements() {
        let mut e = engine();
        let p = e.call(0x00ed_0cdf, &[3]).u32();
        e.register(0x00ec_d1c7, |_, _| 0x1234u32.into_ret());
        e.register(0x00ec_d291, |_, _| Ret::default());
        e.call_log = Some(vec![]);
        assert_eq!(e.call(0x00ec_cf5d, &[0, 0]).u32(), 0x1234);
        assert_eq!(e.call(0x00ec_cf5d, &[p, 0]).u32(), 0);
        assert_eq!(e.mem.asked_size(p), Some(3));
        assert_eq!(
            e.call_log.unwrap(),
            [
                (0x00ec_cf5d, vec![0, 0]),
                (0x00ec_d1c7, vec![0]),
                (0x00ec_cf5d, vec![p, 0]),
                (0x00ec_d291, vec![p]),
            ]
        );
    }

    #[test]
    fn realloc_growth_replaces_the_block_and_oversize_keeps_it() {
        let mut e = engine();
        let p = e.call(0x00ed_0cdf, &[3]).u32();
        e.mem.write(p, b"abc");
        let q = e.call(0x00ec_cf5d, &[p, 9]).u32();
        assert!(freed(&e, p));
        assert_eq!(e.mem.asked_size(p), None);
        assert_eq!(e.mem.asked_size(q), Some(9));
        assert_eq!(e.mem.bytes(q, 9), b"abc\0\0\0\0\0\0");
        e.register(0x00ed_e20b, |_, _| 1u32.into_ret());
        e.register(ERRNO, |_, _| ERRNO_FALLBACK.into_ret());
        e.free_hook = Some(|_, _| panic!("oversize freed the block"));
        e.call_log = Some(vec![]);
        assert_eq!(e.call(0x00ec_cf5d, &[q, 0xffff_ffe1]).u32(), 0);
        assert_eq!(
            e.call_log.unwrap(),
            [
                (0x00ec_cf5d, vec![q, 0xffff_ffe1]),
                (0x00ed_e20b, vec![0xffff_ffe1]),
                (ERRNO, vec![]),
            ]
        );
        assert_eq!(e.mem.u32(ERRNO_FALLBACK), 12);
        assert_eq!(e.mem.asked_size(q), Some(9));
        assert_eq!(e.mem.bytes(q, 9), b"abc\0\0\0\0\0\0");
    }

    #[test]
    fn malloc_body_sends_the_exact_limit_to_heap_alloc() {
        let mut e = engine();
        e.mem.set_u32(LOCKS_READY, 42);
        e.mem.set_u32(ACTIVE_HEAP, 1);
        e.register(0x00fd_f1a0, |_, a| {
            assert_eq!(a, &[42, 0, 0xffff_ffe0]);
            123u32.into_ret()
        });
        assert_eq!(e.call(0x00ec_d1c7, &[0xffff_ffe0]).u32(), 123);
    }

    #[test]
    fn malloc_body_over_the_limit_calls_the_handler_and_errno_by_address() {
        let mut e = engine();
        let slot = e.mem.alloc(4);
        e.register(0x00ed_e20b, |_, _| 1u32.into_ret());
        e.register_double(ERRNO, move |_, _| slot.into_ret());
        e.call_log = Some(vec![]);
        assert_eq!(e.call(0x00ec_d1c7, &[0xffff_ffe1]).u32(), 0);
        assert_eq!(e.mem.u32(slot), 12);
        assert_eq!(
            e.call_log.unwrap(),
            [
                (0x00ec_d1c7, vec![0xffff_ffe1]),
                (0x00ed_e20b, vec![0xffff_ffe1]),
                (ERRNO, vec![]),
            ]
        );
    }

    #[test]
    fn malloc_body_looks_up_errno_twice_only_with_new_mode_off() {
        for mode in [0, 1] {
            let mut e = engine();
            e.mem.set_u32(LOCKS_READY, 42);
            e.mem.set_u32(ACTIVE_HEAP, 1);
            e.mem.set_u32(NEW_MODE, mode);
            e.register(0x00fd_f1a0, |_, _| 0u32.into_ret());
            e.register(0x00ed_e20b, |_, _| 0u32.into_ret());
            let first = e.mem.alloc(8);
            let mut slots = [first, first + 4].into_iter();
            e.register_double(ERRNO, move |_, _| slots.next().unwrap().into_ret());
            e.call_log = Some(vec![]);
            assert_eq!(e.call(0x00ec_d1c7, &[17]).u32(), 0);
            assert_eq!(e.mem.u32(first), 12);
            assert_eq!(e.mem.u32(first + 4), if mode == 0 { 12 } else { 0 });
            let middle = if mode == 0 {
                (ERRNO, vec![])
            } else {
                (0x00ed_e20b, vec![17])
            };
            assert_eq!(
                e.call_log.unwrap(),
                [
                    (0x00ec_d1c7, vec![17]),
                    (0x00fd_f1a0, vec![42, 0, 17]),
                    middle,
                    (ERRNO, vec![]),
                ]
            );
        }
    }

    #[test]
    fn malloc_body_reloads_the_heap_and_original_size_after_the_handler() {
        let mut e = engine();
        e.mem.set_u32(LOCKS_READY, 42);
        e.mem.set_u32(ACTIVE_HEAP, 3);
        e.mem.set_u32(NEW_MODE, 1);
        e.register(0x00ec_d178, |_, _| 0u32.into_ret());
        let mut answers = [0u32, 123].into_iter();
        e.register_double(0x00fd_f1a0, move |_, _| answers.next().unwrap().into_ret());
        e.register(0x00ed_e20b, |e, _| {
            e.mem.set_u32(LOCKS_READY, 43);
            e.mem.set_u32(ACTIVE_HEAP, 1);
            1u32.into_ret()
        });
        e.call_log = Some(vec![]);
        assert_eq!(e.call(0x00ec_d1c7, &[17]).u32(), 123);
        assert_eq!(
            e.call_log.unwrap(),
            [
                (0x00ec_d1c7, vec![17]),
                (0x00ec_d178, vec![17]),
                (0x00fd_f1a0, vec![42, 0, 32]),
                (0x00ed_e20b, vec![17]),
                (0x00fd_f1a0, vec![43, 0, 17]),
            ]
        );
    }

    #[test]
    #[should_panic(expected = "exit after the missing heap message")]
    fn malloc_body_reports_a_missing_heap_before_exit() {
        let mut e = engine();
        e.register(0x00ed_2ab7, |_, _| Ret::default());
        e.register(0x00ed_290c, |_, _| Ret::default());
        e.register(0x00ec_cca9, |e, _| {
            assert_eq!(
                e.call_log.as_ref().unwrap(),
                &[
                    (0x00ec_d1c7, vec![17]),
                    (0x00ed_2ab7, vec![]),
                    (0x00ed_290c, vec![0x1e]),
                    (0x00ec_cca9, vec![0xff]),
                ]
            );
            panic!("exit after the missing heap message")
        });
        e.call_log = Some(vec![]);
        e.call(0x00ec_d1c7, &[17]);
    }

    #[test]
    fn freea_requires_the_entire_heap_marker() {
        let mut e = engine();
        e.register(0x00ec_d291, |_, _| panic!("unexpected release"));
        let p = e.mem.alloc(16);
        for marker in [0x0001_dddd, 0xcccc] {
            e.mem.set_u32(p, marker);
            e.call(0x00ec_8e14, &[p + 8]);
        }
        e.call(0x00ec_8e14, &[0]);
        assert!(!freed(&e, p));
    }

    #[test]
    fn malloc_body_picks_the_heap_and_reports_failures() {
        let mut e = engine();
        e.mem.set_u32(LOCKS_READY, 0x0044_0000);
        e.register(IMPORT_HEAP_ALLOC, |_, a| {
            assert_eq!(&a[..2], &[0x0044_0000, 0]);
            (0x0010_0000 + a[2]).into_ret()
        });
        e.mem.set_u32(ACTIVE_HEAP, 1);
        assert_eq!(e.call(0x00ec_d1c7, &[0]).u32(), 0x0010_0001);
        assert_eq!(e.call(0x00ec_d1c7, &[0x21]).u32(), 0x0010_0021);
        // Other heaps round up to 16 bytes; the small-block heap goes first.
        e.mem.set_u32(ACTIVE_HEAP, 3);
        e.register(SMALL_BLOCK_ALLOC, |_, a| u32::from(a[0] == 8).into_ret());
        assert_eq!(e.call(0x00ec_d1c7, &[8]).u32(), 1);
        assert_eq!(e.call(0x00ec_d1c7, &[0x21]).u32(), 0x0010_0030);
        e.mem.set_u32(ACTIVE_HEAP, 2);
        assert_eq!(e.call(0x00ec_d1c7, &[0]).u32(), 0x0010_0010);
        // Failures: ENOMEM; with _newmode the new handler gets a retry.
        e.register(IMPORT_HEAP_ALLOC, |_, _| 0u32.into_ret());
        e.register_double(CALL_NEW_HANDLER, |e, _| {
            // The handler frees memory: the next attempt succeeds.
            e.register(IMPORT_HEAP_ALLOC, |_, _| 0x0020_0000u32.into_ret());
            1u32.into_ret()
        });
        assert_eq!(e.call(0x00ec_d1c7, &[4]).u32(), 0);
        assert_eq!(e.mem.u32(ERRNO_FALLBACK), 0xc);
        e.mem.set_u32(NEW_MODE, 1);
        e.call_log = Some(vec![]);
        assert_eq!(e.call(0x00ec_d1c7, &[4]).u32(), 0x0020_0000);
        assert_eq!(calls_to(&e, CALL_NEW_HANDLER), vec![vec![4]]);
        // Too large: the new handler, ENOMEM, 0.
        e.mem.set_u32(ERRNO_FALLBACK, 0);
        e.call_log = Some(vec![]);
        assert_eq!(e.call(0x00ec_d1c7, &[0xffff_fff0]).u32(), 0);
        assert_eq!(calls_to(&e, CALL_NEW_HANDLER), vec![vec![0xffff_fff0]]);
        assert_eq!(e.mem.u32(ERRNO_FALLBACK), 0xc);
    }

    #[test]
    fn freea_frees_only_heap_buffers() {
        let mut e = engine();
        let heap = e.mem.alloc(0x20);
        e.mem.set_u32(heap, 0xdddd);
        let stack = e.mem.alloc(0x20);
        e.mem.set_u32(stack, 0xcccc);
        e.call(0x00ec_8e14, &[heap + 8]);
        e.call(0x00ec_8e14, &[stack + 8]);
        e.call(0x00ec_8e14, &[0]);
        assert!(freed(&e, heap));
        assert!(!freed(&e, stack));
    }

    #[test]
    fn freea_calls_free_by_address() {
        let mut e = engine();
        let heap = e.mem.alloc(0x20);
        e.mem.set_u32(heap, 0xdddd);
        e.register(FREE_CRT, |_, _| Ret::default());
        e.call_log = Some(vec![]);
        e.call(0x00ec_8e14, &[heap + 8]);
        assert_eq!(calls_to(&e, FREE_CRT), vec![vec![heap]]);
        assert!(!freed(&e, heap));
    }

    #[test]
    fn realloc_keeps_the_bytes_and_follows_the_exe_s_edges() {
        let mut e = Engine::new();
        let thread_data = e.mem.alloc(0x80);
        e.register_double(GETPTD_NOEXIT, move |_, _| thread_data.into_ret());
        let a = e.call(0x00ed0cdf, &args![6u32]).u32();
        e.mem.write(a, b"abcdef");
        assert_eq!(e.call(0x00ec_d31f, &args![a]).u32(), 6);
        let b = e.call(0x00ec_cf5d, &args![a, 3u32]).u32();
        assert_eq!(e.mem.bytes(b, 3), b"abc");
        assert_eq!(e.call(0x00ec_d31f, &args![b]).u32(), 3);
        let c = e.call(0x00ec_cf5d, &args![b, 0x40u32]).u32();
        assert_eq!(e.mem.bytes(c, 4), b"abc\0");
        // The CRT heap that malloc uses for a null block. Size 0 frees and answers null.
        e.map(LOCKS_READY & !0xfff, 0x1000);
        e.mem.set_u32(LOCKS_READY, 1);
        e.mem.set_u32(ACTIVE_HEAP, 1);
        e.register(IMPORT_HEAP_ALLOC, |e, a| malloc(e, a[2]).into_ret());
        let d = e.call(0x00ec_cf5d, &args![0u32, 8u32]).u32();
        assert_ne!(d, 0);
        assert_eq!(e.call(0x00ec_cf5d, &args![d, 0u32]).u32(), 0);
        assert!(e.mem.asked_size(d).is_none());
        // Too big: the new handler, ENOMEM, null, the block kept.
        let called = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let seen = called.clone();
        e.register_double(CALL_NEW_HANDLER, move |_, a| {
            seen.set(a[0]);
            Ret::default()
        });
        assert_eq!(e.call(0x00ec_cf5d, &args![c, 0xffff_fff0u32]).u32(), 0);
        assert_eq!(called.get(), 0xffff_fff0);
        assert_eq!(errno_value(&mut e), 0xc);
        assert_eq!(e.call(0x00ec_d31f, &args![c]).u32(), 0x40);
    }

    #[test]
    fn msize_of_null_is_einval_and_minus_one() {
        let mut e = Engine::new();
        let thread_data = e.mem.alloc(0x80);
        e.register_double(GETPTD_NOEXIT, move |_, _| thread_data.into_ret());
        e.register(0x00ec_7c30, |_, _| Ret::default());
        assert_eq!(e.call(0x00ec_d31f, &args![0u32]).u32(), 0xffff_ffff);
        assert_eq!(errno_value(&mut e), 0x16);
    }
}
