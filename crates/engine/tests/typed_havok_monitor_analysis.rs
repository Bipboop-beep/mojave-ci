//! Differential fixtures for Havok monitor analysis.
use engine as _;
mod hkmonitorstreamanalyzer_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitor_analysis::hkmonitorstreamanalyzer_dispatch;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const BAR_SCALE: u32 = 0x0102_fc70;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const CHILDREN: u32 = 0x30;

    const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;

    const COLOR_MAP_DELETE: u32 = 0x00a2_9680;

    const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;

    const COUNTS: u32 = 0x20;

    const CRT_MEMSET: u32 = 0x00ec_61c0;

    const DEFAULT_TOTAL: u32 = 0x0101_3974;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const FTOL: u32 = 0x00ec_62c0;

    const HUNDRED: u32 = 0x0101_7a40;

    const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;

    const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;

    const LIMIT_UNSET: u32 = 0x0101_2054;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00cb_1280;

    const NODE_NAME: u32 = 0x4c;

    const NODE_SIZE: u32 = 0x58;

    const NOT_OWNED: u32 = 0x8000_0000;

    const ONE_DOUBLE: u32 = 0x0101_2070;

    const PRINTF: u32 = 0x00cc_0410;

    const QUARTER: u32 = 0x0102_90b0;

    const SMOOTHING: u32 = 0x0103_c7c8;

    const SMOOTH_LIMIT: u32 = 0x011b_dd84;

    const SNPRINTF: u32 = 0x00cb_0f60;

    const START_UNSET: u32 = 0x010e_a720;

    const STREAM_PUT_CHAR: u32 = 0x00cc_01a0;

    const STREAM_PUT_STRING: u32 = 0x00cc_01c0;

    const STREAM_WRITE: u32 = 0x00cc_0470;

    const STR_CASE_CMP: u32 = 0x00cb_0fe0;

    const STR_CMP: u32 = 0x00cb_0fa0;

    const STR_LEN: u32 = 0x00cb_10d0;

    const TEXT_STREAM_DELETE: u32 = 0x00cc_00e0;

    const TEXT_STREAM_NEW: u32 = 0x00cc_0630;

    const THOUSAND: u32 = 0x0101_7b70;

    const THOUSANDTH: u32 = 0x0101_6978;

    const TICK_THRESHOLD: u32 = 0x0101_712c;

    const TWO_POW_32: u32 = 0x0109_9378;

    const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;

    const ALLOCATE: u32 = 0x4500_0100;

    const FREE_BLOCK: u32 = 0x4500_0101;

    const FREE_DATA: u32 = 0x4500_0102;

    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let new = e.mem.alloc(capacity.max(1) * element);
        if old != 0 && size != 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    fn node(e: &mut Engine, name: u32, values: [f32; 8], counts: [u16; 8]) -> u32 {
        let node = e.mem.alloc(NODE_SIZE);
        for (slot, value) in values.into_iter().enumerate() {
            e.mem.set_f32(node + 4 * slot as u32, value);
        }
        for (slot, count) in counts.into_iter().enumerate() {
            e.mem.set_u16(node + COUNTS + 2 * slot as u32, count);
        }
        e.mem.set_u32(node + NODE_NAME, name);
        e.mem.set_u32(node + CHILDREN + 8, NOT_OWNED);
        node
    }

    fn text(e: &mut Engine, string: &str) -> u32 {
        let at = e.mem.alloc(string.len() as u32 + 1);
        e.mem.set_cstr(at, string.as_bytes());
        at
    }

    fn adopt(e: &mut Engine, parent: u32, child: u32) {
        let mut data = e.mem.u32(parent + CHILDREN);
        if data == 0 {
            data = e.mem.alloc(64);
            e.mem.set_u32(parent + CHILDREN, data);
            e.mem.set_u32(parent + CHILDREN + 8, 16 | NOT_OWNED);
        }
        let size = e.mem.u32(parent + CHILDREN + 4);
        e.mem.set_u32(data + 4 * size, child);
        e.mem.set_u32(parent + CHILDREN + 4, size + 1);
        e.mem.set_u32(child + 0x48, parent);
    }

    fn named(e: &mut Engine, name: &str) -> u32 {
        let name = text(e, name);
        node(e, name, [0.0; 8], [0; 8])
    }

    fn router_of(e: &mut Engine) -> u32 {
        e.call(MEMORY_ROUTER, &args![]).u32()
    }

    #[test]
    fn the_child_search_tries_the_hint_first_and_then_every_child() {
        Diff::new(entry!(0x00e0_c690, hkmonitorstreamanalyzer_dispatch::the_child_search_tries_the_hint_first_and_then_every_child(u32, u32, Ptr) -> bool)).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, 0x4400_0000);
                let router = e.mem.alloc(0x24);
                for offset in [0xc, 0x10, 0x14] {
                    e.mem.set_u32(router + offset, allocator);
                }
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register(ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register(FREE_BLOCK, |_, _| Ret::default());
                e.register(FREE_DATA, |_, _| Ret::default());
                e.register(PRINTF, |_, _| Ret::default());
                e.register(SNPRINTF, |_, _| Ret::default());
                e.register(MEM_SET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(ARRAY_RESERVE, |e, a| {
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                e.register(ARRAY_RESERVE_MORE, |e, a| {
                    let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                    grow(e, a[1], (capacity * 2).max(4), a[2]);
                    Ret::default()
                });
                e.register(STR_CMP, |e, a| {
                    let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(STR_CASE_CMP, |e, a| {
                    let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                    let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(0x00dd_eff0, |_, _| Ret::default());
                e.register(STR_LEN, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                e.register(CRT_MEMSET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(FTOL, |_, a| {
                    let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    Ret {
                        eax: value.trunc() as i64 as u32,
                        ..Ret::default()
                    }
                });
                e.register(EASY_ALLOC, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(8)),
                    ..Ret::default()
                });
                for address in [
                    EASY_FREE,
                    STREAM_WRITE,
                    STREAM_PUT_CHAR,
                    STREAM_PUT_STRING,
                    TEXT_STREAM_NEW,
                    TEXT_STREAM_DELETE,
                    COLOR_MAP_RESERVE,
                    COLOR_MAP_CLEAR,
                    COLOR_MAP_DELETE,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                e.mem.set_f64(HUNDRED, 100.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
                e.mem.set_f64(ONE_DOUBLE, 1.0);
                e.mem.set_f32(LIMIT_UNSET, -1.0);
                e.mem.set_f32(TICK_THRESHOLD, 5.0);
                e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
                e.mem.set_f64(THOUSAND, 1000.0);
                e.mem.set_f64(QUARTER, 0.25);
                e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
                e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
                e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
                e.mem.set_f32(START_UNSET, 1.0e30);
                e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
                e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
                e.mem.set_f64(BAR_SCALE, 20.0);

                let parent = named(e, "root");
                for name in ["a", "b", "c"] {
                    let child = named(e, name);
                    adopt(e, parent, child);
                }
                let wanted = text(e, "c");
                let index = e.mem.alloc(4);

                e.mem.set_u32(index, 2-case.word(0));
                args![parent, wanted, index].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_named_child_lookup_can_fall_back_to_the_first_child() {
        Diff::new(entry!(0x00e0_cb80, hkmonitorstreamanalyzer_dispatch::the_named_child_lookup_can_fall_back_to_the_first_child(u32, u32, u8) -> u32)).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, 0x4400_0000);
                let router = e.mem.alloc(0x24);
                for offset in [0xc, 0x10, 0x14] {
                    e.mem.set_u32(router + offset, allocator);
                }
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register(ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register(FREE_BLOCK, |_, _| Ret::default());
                e.register(FREE_DATA, |_, _| Ret::default());
                e.register(PRINTF, |_, _| Ret::default());
                e.register(SNPRINTF, |_, _| Ret::default());
                e.register(MEM_SET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(ARRAY_RESERVE, |e, a| {
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                e.register(ARRAY_RESERVE_MORE, |e, a| {
                    let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                    grow(e, a[1], (capacity * 2).max(4), a[2]);
                    Ret::default()
                });
                e.register(STR_CMP, |e, a| {
                    let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(STR_CASE_CMP, |e, a| {
                    let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                    let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(0x00dd_eff0, |_, _| Ret::default());
                e.register(STR_LEN, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                e.register(CRT_MEMSET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(FTOL, |_, a| {
                    let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    Ret {
                        eax: value.trunc() as i64 as u32,
                        ..Ret::default()
                    }
                });
                e.register(EASY_ALLOC, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(8)),
                    ..Ret::default()
                });
                for address in [
                    EASY_FREE,
                    STREAM_WRITE,
                    STREAM_PUT_CHAR,
                    STREAM_PUT_STRING,
                    TEXT_STREAM_NEW,
                    TEXT_STREAM_DELETE,
                    COLOR_MAP_RESERVE,
                    COLOR_MAP_CLEAR,
                    COLOR_MAP_DELETE,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                e.mem.set_f64(HUNDRED, 100.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
                e.mem.set_f64(ONE_DOUBLE, 1.0);
                e.mem.set_f32(LIMIT_UNSET, -1.0);
                e.mem.set_f32(TICK_THRESHOLD, 5.0);
                e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
                e.mem.set_f64(THOUSAND, 1000.0);
                e.mem.set_f64(QUARTER, 0.25);
                e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
                e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
                e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
                e.mem.set_f32(START_UNSET, 1.0e30);
                e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
                e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
                e.mem.set_f64(BAR_SCALE, 20.0);

                let parent = named(e, "root");
                let first = named(e, "a");
                let second = named(e, "b");
                adopt(e, parent, first);
                adopt(e, parent, second);
                let wanted = text(e, "b");
                let _missing = text(e, "z");
                args![parent, wanted, case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_next_named_child_lookup_starts_after_the_given_child() {
        Diff::new(entry!(0x00e0_cbe0, hkmonitorstreamanalyzer_dispatch::the_next_named_child_lookup_starts_after_the_given_child(u32, u32, u32) -> u32)).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1,3])]).setup(|e, c| {
                e.map(0x0100_0000, 0x0030_0000);
                e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, 0x4400_0000);
                let router = e.mem.alloc(0x24);
                for offset in [0xc, 0x10, 0x14] {
                    e.mem.set_u32(router + offset, allocator);
                }
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register(ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register(FREE_BLOCK, |_, _| Ret::default());
                e.register(FREE_DATA, |_, _| Ret::default());
                e.register(PRINTF, |_, _| Ret::default());
                e.register(SNPRINTF, |_, _| Ret::default());
                e.register(MEM_SET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(ARRAY_RESERVE, |e, a| {
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                e.register(ARRAY_RESERVE_MORE, |e, a| {
                    let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                    grow(e, a[1], (capacity * 2).max(4), a[2]);
                    Ret::default()
                });
                e.register(STR_CMP, |e, a| {
                    let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(STR_CASE_CMP, |e, a| {
                    let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                    let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(0x00dd_eff0, |_, _| Ret::default());
                e.register(STR_LEN, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                e.register(CRT_MEMSET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(FTOL, |_, a| {
                    let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    Ret {
                        eax: value.trunc() as i64 as u32,
                        ..Ret::default()
                    }
                });
                e.register(EASY_ALLOC, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(8)),
                    ..Ret::default()
                });
                for address in [
                    EASY_FREE,
                    STREAM_WRITE,
                    STREAM_PUT_CHAR,
                    STREAM_PUT_STRING,
                    TEXT_STREAM_NEW,
                    TEXT_STREAM_DELETE,
                    COLOR_MAP_RESERVE,
                    COLOR_MAP_CLEAR,
                    COLOR_MAP_DELETE,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                e.mem.set_f64(HUNDRED, 100.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
                e.mem.set_f64(ONE_DOUBLE, 1.0);
                e.mem.set_f32(LIMIT_UNSET, -1.0);
                e.mem.set_f32(TICK_THRESHOLD, 5.0);
                e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
                e.mem.set_f64(THOUSAND, 1000.0);
                e.mem.set_f64(QUARTER, 0.25);
                e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
                e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
                e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
                e.mem.set_f32(START_UNSET, 1.0e30);
                e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
                e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
                e.mem.set_f64(BAR_SCALE, 20.0);

                let parent = named(e, "root");
                let children: Vec<u32> = ["a", "b", "c", "b"]
                    .into_iter()
                    .map(|name| {
                        let child = named(e, name);
                        adopt(e, parent, child);
                        child
                    })
                    .collect();
                let wanted = text(e, "b");
                args![parent,children[c.word(0) as usize],wanted].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_hint_clearer_zeroes_one_word_of_each_element_and_the_word_at_0x10() {
        Diff::new(entry!(0x00e0_ccf0, hkmonitorstreamanalyzer_dispatch::the_hint_clearer_zeroes_one_word_of_each_element_and_the_word_at_0x10(Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, 0x4400_0000);
                let router = e.mem.alloc(0x24);
                for offset in [0xc, 0x10, 0x14] {
                    e.mem.set_u32(router + offset, allocator);
                }
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register(ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register(FREE_BLOCK, |_, _| Ret::default());
                e.register(FREE_DATA, |_, _| Ret::default());
                e.register(PRINTF, |_, _| Ret::default());
                e.register(SNPRINTF, |_, _| Ret::default());
                e.register(MEM_SET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(ARRAY_RESERVE, |e, a| {
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                e.register(ARRAY_RESERVE_MORE, |e, a| {
                    let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                    grow(e, a[1], (capacity * 2).max(4), a[2]);
                    Ret::default()
                });
                e.register(STR_CMP, |e, a| {
                    let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(STR_CASE_CMP, |e, a| {
                    let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                    let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(0x00dd_eff0, |_, _| Ret::default());
                e.register(STR_LEN, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                e.register(CRT_MEMSET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(FTOL, |_, a| {
                    let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    Ret {
                        eax: value.trunc() as i64 as u32,
                        ..Ret::default()
                    }
                });
                e.register(EASY_ALLOC, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(8)),
                    ..Ret::default()
                });
                for address in [
                    EASY_FREE,
                    STREAM_WRITE,
                    STREAM_PUT_CHAR,
                    STREAM_PUT_STRING,
                    TEXT_STREAM_NEW,
                    TEXT_STREAM_DELETE,
                    COLOR_MAP_RESERVE,
                    COLOR_MAP_CLEAR,
                    COLOR_MAP_DELETE,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                e.mem.set_f64(HUNDRED, 100.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
                e.mem.set_f64(ONE_DOUBLE, 1.0);
                e.mem.set_f32(LIMIT_UNSET, -1.0);
                e.mem.set_f32(TICK_THRESHOLD, 5.0);
                e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
                e.mem.set_f64(THOUSAND, 1000.0);
                e.mem.set_f64(QUARTER, 0.25);
                e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
                e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
                e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
                e.mem.set_f32(START_UNSET, 1.0e30);
                e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
                e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
                e.mem.set_f64(BAR_SCALE, 20.0);

                let this = e.mem.alloc(0x20);
                let elements = e.mem.alloc(36);
                for word in 0..9 {
                    e.mem.set_u32(elements + 4 * word, 0x1000 + word);
                }
                e.mem.set_u32(this, elements);
                e.mem.set_u32(this + 4, 3);
                e.mem.set_u32(this + 0x10, 77+case.word(0));
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_monitor_stream_analyzer_node_destructor() {
        Diff::new(entry!(
            0x00e0_d0a0,
            hkmonitorstreamanalyzer_dispatch::hk_monitor_stream_analyzer_node_destructor(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, 0x4400_0000);
            let router = e.mem.alloc(0x24);
            for offset in [0xc, 0x10, 0x14] {
                e.mem.set_u32(router + offset, allocator);
            }
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(FREE_BLOCK, |_, _| Ret::default());
            e.register(FREE_DATA, |_, _| Ret::default());
            e.register(PRINTF, |_, _| Ret::default());
            e.register(SNPRINTF, |_, _| Ret::default());
            e.register(MEM_SET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(ARRAY_RESERVE, |e, a| {
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                grow(e, a[1], (capacity * 2).max(4), a[2]);
                Ret::default()
            });
            e.register(STR_CMP, |e, a| {
                let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(STR_CASE_CMP, |e, a| {
                let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(0x00dd_eff0, |_, _| Ret::default());
            e.register(STR_LEN, |e, a| Ret {
                eax: e.mem.cstr(a[0]).len() as u32,
                ..Ret::default()
            });
            e.register(CRT_MEMSET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(FTOL, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value.trunc() as i64 as u32,
                    ..Ret::default()
                }
            });
            e.register(EASY_ALLOC, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(8)),
                ..Ret::default()
            });
            for address in [
                EASY_FREE,
                STREAM_WRITE,
                STREAM_PUT_CHAR,
                STREAM_PUT_STRING,
                TEXT_STREAM_NEW,
                TEXT_STREAM_DELETE,
                COLOR_MAP_RESERVE,
                COLOR_MAP_CLEAR,
                COLOR_MAP_DELETE,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.mem.set_f64(HUNDRED, 100.0);
            e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
            e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
            e.mem.set_f64(ONE_DOUBLE, 1.0);
            e.mem.set_f32(LIMIT_UNSET, -1.0);
            e.mem.set_f32(TICK_THRESHOLD, 5.0);
            e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
            e.mem.set_f64(THOUSAND, 1000.0);
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
            e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
            e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
            e.mem.set_f32(START_UNSET, 1.0e30);
            e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
            e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
            e.mem.set_f64(BAR_SCALE, 20.0);

            e.register(0x00dd_eff0, |_, _| Ret::default());
            let node = named(e, "n");
            let (first, second) = (named(e, "a"), named(e, "b"));
            adopt(e, node, first);
            adopt(e, node, second);

            let data = e.mem.u32(node + CHILDREN);
            e.mem.set_u32(data + 8, 0);
            e.mem.set_u32(node + CHILDREN + 4, 3);
            e.mem.set_u32(node + CHILDREN + 8, 4);
            let router = router_of(e);
            let allocator = e.mem.u32(router + 0x10);

            let other_allocator = e.mem.alloc(4);
            let table = e.mem.u32(allocator);
            e.mem.set_u32(other_allocator, table);
            e.mem.set_u32(
                router + 0x14,
                if case.word(0) == 0 {
                    other_allocator
                } else {
                    allocator
                },
            );

            args![node].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmonitorstreamanalyzer_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitor_analysis::hkmonitorstreamanalyzer_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const BAR_SCALE: u32 = 0x0102_fc70;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const CHILDREN: u32 = 0x30;

    const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;

    const COLOR_MAP_DELETE: u32 = 0x00a2_9680;

    const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;

    const COUNTS: u32 = 0x20;

    const CRT_MEMSET: u32 = 0x00ec_61c0;

    const DEFAULT_TOTAL: u32 = 0x0101_3974;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const FTOL: u32 = 0x00ec_62c0;

    const HUNDRED: u32 = 0x0101_7a40;

    const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;

    const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;

    const LIMIT_UNSET: u32 = 0x0101_2054;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00cb_1280;

    const NODE_NAME: u32 = 0x4c;

    const NODE_SIZE: u32 = 0x58;

    const NOT_OWNED: u32 = 0x8000_0000;

    const ONE_DOUBLE: u32 = 0x0101_2070;

    const PRINTF: u32 = 0x00cc_0410;

    const QUARTER: u32 = 0x0102_90b0;

    const SMOOTHING: u32 = 0x0103_c7c8;

    const SMOOTH_LIMIT: u32 = 0x011b_dd84;

    const SNPRINTF: u32 = 0x00cb_0f60;

    const START_UNSET: u32 = 0x010e_a720;

    const STREAM_PUT_CHAR: u32 = 0x00cc_01a0;

    const STREAM_PUT_STRING: u32 = 0x00cc_01c0;

    const STREAM_WRITE: u32 = 0x00cc_0470;

    const STR_CASE_CMP: u32 = 0x00cb_0fe0;

    const STR_CMP: u32 = 0x00cb_0fa0;

    const STR_LEN: u32 = 0x00cb_10d0;

    const TEXT_STREAM_DELETE: u32 = 0x00cc_00e0;

    const TEXT_STREAM_NEW: u32 = 0x00cc_0630;

    const THOUSAND: u32 = 0x0101_7b70;

    const THOUSANDTH: u32 = 0x0101_6978;

    const TICK_THRESHOLD: u32 = 0x0101_712c;

    const TWO_POW_32: u32 = 0x0109_9378;

    const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;

    const ALLOCATE: u32 = 0x4500_0100;

    const FRAMES: [&[(&str, f32, u16)]; 2] = [
        &[("Main", 10.0, 1), ("Other", 2.0, 1)],
        &[("Main", 30.0, 1), ("Other", 4.0, 1)],
    ];

    const FREE_BLOCK: u32 = 0x4500_0101;

    const FREE_DATA: u32 = 0x4500_0102;

    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let new = e.mem.alloc(capacity.max(1) * element);
        if old != 0 && size != 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    fn record_printf(e: &mut Engine) -> Rc<RefCell<Vec<PrintEvent>>> {
        let events = Rc::new(RefCell::new(Vec::new()));
        let seen = events.clone();
        e.register_double(PRINTF, move |e, a| {
            let indented = [
                0x010e_a7d4u32,
                0x010e_a7bc,
                0x010e_a784,
                0x010e_a768,
                0x010e_a7a0,
                0x010e_a754,
                0x010e_a724,
            ];
            if indented.contains(&a[1]) {
                let length = e.mem.cstr(a[2]).len();
                seen.borrow_mut().push((a[1], length, a[3..].to_vec()));
            } else {
                seen.borrow_mut().push((a[1], 0, a[2..].to_vec()));
            }
            Ret::default()
        });
        events
    }

    fn text(e: &mut Engine, string: &str) -> u32 {
        let at = e.mem.alloc(string.len() as u32 + 1);
        e.mem.set_cstr(at, string.as_bytes());
        at
    }

    fn thread_tree(e: &mut Engine, frames: &[&[(&str, f32, u16)]]) -> u32 {
        let tree = named(e, "thread");
        for (index, timers) in frames.iter().enumerate() {
            let frame = named(e, &format!("frame {index}"));
            adopt(e, tree, frame);
            for (name, value, count) in timers.iter() {
                let timer = named(e, name);
                e.mem.set_f32(timer, *value);
                e.mem.set_u16(timer + COUNTS, *count);
                adopt(e, frame, timer);
            }
        }
        tree
    }

    fn tree_array(e: &mut Engine, trees: &[u32]) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(4 * trees.len().max(1) as u32);
        for (index, tree) in trees.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *tree);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, trees.len() as u32);
        e.mem.set_u32(array + 8, trees.len() as u32 | NOT_OWNED);
        array
    }

    type PrintEvent = (u32, usize, Vec<u32>);

    fn adopt(e: &mut Engine, parent: u32, child: u32) {
        let mut data = e.mem.u32(parent + CHILDREN);
        if data == 0 {
            data = e.mem.alloc(64);
            e.mem.set_u32(parent + CHILDREN, data);
            e.mem.set_u32(parent + CHILDREN + 8, 16 | NOT_OWNED);
        }
        let size = e.mem.u32(parent + CHILDREN + 4);
        e.mem.set_u32(data + 4 * size, child);
        e.mem.set_u32(parent + CHILDREN + 4, size + 1);
        e.mem.set_u32(child + 0x48, parent);
    }

    fn named(e: &mut Engine, name: &str) -> u32 {
        let name = text(e, name);
        node(e, name, [0.0; 8], [0; 8])
    }

    fn node(e: &mut Engine, name: u32, values: [f32; 8], counts: [u16; 8]) -> u32 {
        let node = e.mem.alloc(NODE_SIZE);
        for (slot, value) in values.into_iter().enumerate() {
            e.mem.set_f32(node + 4 * slot as u32, value);
        }
        for (slot, count) in counts.into_iter().enumerate() {
            e.mem.set_u16(node + COUNTS + 2 * slot as u32, count);
        }
        e.mem.set_u32(node + NODE_NAME, name);
        e.mem.set_u32(node + CHILDREN + 8, NOT_OWNED);
        node
    }

    #[test]
    fn write_statistics_details_summary_frame_scale() {
        check_frame_scale(4);
    }

    #[test]
    fn write_statistics_details_unmerged_frame_scale() {
        check_frame_scale(0x10);
    }

    fn check_frame_scale(flags: u32) {
        let mut e = Engine::new_untyped_for_test();
        e.map(0x0100_0000, 0x0030_0000);
        for address in [PRINTF, 0x00e0_d000, 0x00e0_d880, 0x00e0_cb80, 0x00e0_d0a0] {
            e.register(address, |_, _| Ret::default());
        }
        let tree = thread_tree(&mut e, &FRAMES);
        let array = tree_array(&mut e, &[tree]);
        let stream = e.mem.alloc(8);
        let name = text(&mut e, "Main");
        let scales = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&scales);
        e.register_double(0x00e0_c8e0, move |_, a| {
            seen.borrow_mut().push(a[3..].to_vec());
            Ret::default()
        });
        // Both the summary of each frame and its unmerged tree take one scale word.
        e.call(0x00e0_fec0, &[stream, array, 1, 0, flags, name, 0]);
        assert_eq!(*scales.borrow(), vec![vec![1.0f32.to_bits()]; FRAMES.len()]);
    }

    #[test]
    fn hk_monitor_stream_analyzer_write_statistics_details() {
        Diff::new(entry!(
            0x00e0_fec0,
            hkmonitorstreamanalyzer_geometry::hk_monitor_stream_analyzer_write_statistics_details(
                u32, Ptr, i32, i32, u32, u32, u8
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, 0x4400_0000);
            let router = e.mem.alloc(0x24);
            for offset in [0xc, 0x10, 0x14] {
                e.mem.set_u32(router + offset, allocator);
            }
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(FREE_BLOCK, |_, _| Ret::default());
            e.register(FREE_DATA, |_, _| Ret::default());
            e.register(PRINTF, |_, _| Ret::default());
            e.register(SNPRINTF, |_, _| Ret::default());
            e.register(MEM_SET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(ARRAY_RESERVE, |e, a| {
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                grow(e, a[1], (capacity * 2).max(4), a[2]);
                Ret::default()
            });
            e.register(STR_CMP, |e, a| {
                let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(STR_CASE_CMP, |e, a| {
                let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                Ret {
                    eax: match first.cmp(&second) {
                        std::cmp::Ordering::Less => u32::MAX,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    },
                    ..Ret::default()
                }
            });
            e.register(0x00dd_eff0, |_, _| Ret::default());
            e.register(STR_LEN, |e, a| Ret {
                eax: e.mem.cstr(a[0]).len() as u32,
                ..Ret::default()
            });
            e.register(CRT_MEMSET, |e, a| {
                for at in 0..a[2] {
                    e.mem.set_u8(a[0] + at, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(FTOL, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value.trunc() as i64 as u32,
                    ..Ret::default()
                }
            });
            e.register(EASY_ALLOC, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(8)),
                ..Ret::default()
            });
            for address in [
                EASY_FREE,
                STREAM_WRITE,
                STREAM_PUT_CHAR,
                STREAM_PUT_STRING,
                TEXT_STREAM_NEW,
                TEXT_STREAM_DELETE,
                COLOR_MAP_RESERVE,
                COLOR_MAP_CLEAR,
                COLOR_MAP_DELETE,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.mem.set_f64(HUNDRED, 100.0);
            e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
            e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
            e.mem.set_f64(ONE_DOUBLE, 1.0);
            e.mem.set_f32(LIMIT_UNSET, -1.0);
            e.mem.set_f32(TICK_THRESHOLD, 5.0);
            e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
            e.mem.set_f64(THOUSAND, 1000.0);
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
            e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
            e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
            e.mem.set_f32(START_UNSET, 1.0e30);
            e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
            e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
            e.mem.set_f64(BAR_SCALE, 20.0);

            let _events = record_printf(e);
            let tree = thread_tree(e, &FRAMES);
            let (trees, threads, spus, flags, combine) = (&[tree], 1, 0, 1, 1);

            let array = tree_array(e, trees);
            let stream = e.mem.alloc(8);
            let name = text(e, if case.word(0) == 0 { "Main" } else { "Worker" });

            args![stream, array, threads, spus, flags, name, combine].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmonitorstreamanalyzer_monitoring {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitor_analysis::hkmonitorstreamanalyzer_monitoring;
    #[test]
    fn hk_monitor_stream_analyzer_get_timer_limits() {
        Diff::new(entry!(
            0x00e0_dd30,
            hkmonitorstreamanalyzer_monitoring::hk_monitor_stream_analyzer_get_timer_limits(
                u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010e_a000, 0x1000);
            e.mem.set_f32(0x010e_a720, 1.0e20);
            let trees = e.mem.alloc(12);
            let list = e.mem.alloc(4);
            let tree = e.mem.alloc(0x60);
            let frames = e.mem.alloc(4);
            let node = e.mem.alloc(0x60);
            let slots = e.mem.alloc(4);
            let child = e.mem.alloc(0x60);
            e.mem.set_u32(trees, list);
            e.mem.set_u32(trees + 4, 1);
            e.mem.set_u32(list, tree);
            e.mem.set_u32(tree + 0x30, frames);
            e.mem.set_u32(tree + 0x34, 1);
            e.mem.set_u32(frames, node);
            e.mem.set_u32(node + 0x30, slots);
            e.mem.set_u32(node + 0x34, 1);
            e.mem.set_u32(slots, child);
            e.mem.set_f64(child + 0x40, 2.25);
            e.mem.set_f32(child, 0.75);
            let range = e.mem.alloc(0x30);
            e.mem.set_u32(range + 4, 1);
            e.mem.set_f32(range + 0x18, 3.0);
            e.mem.set_f32(range + 0x1c, 0.125);
            let infos = e.mem.alloc(4);
            let table = e.mem.alloc(12);
            let records = e.mem.alloc(0x24);
            e.mem.set_u32(infos, table);
            e.mem.set_u32(table, records);
            let limit = e.mem.alloc(4);
            let starts = e.mem.alloc(12);
            let data = e.mem.alloc(4);
            e.mem.set_u32(starts, data);
            e.mem.set_u32(starts + 8, 1);
            let router = e.mem.alloc(0x20);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            args![trees, range, infos, limit, starts].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmonitorstreamanalyzer_native_data {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitor_analysis::hkmonitorstreamanalyzer_native_data;
    #[test]
    fn create_new_node() {
        Diff::new(entry!(0x00e0_d100, hkmonitorstreamanalyzer_native_data::create_new_node(u32, u32, u32, u8) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let parent = e.mem.alloc(0x60);
                let child = e.mem.alloc(0x60);
                let list = e.mem.alloc(4);
                e.mem.set_u32(parent + 0x30, list);
                e.mem.set_u32(parent + 0x34, 1);
                e.mem.set_u32(list, child);
                let name = e.mem.alloc(4);
                e.mem.set_u32(name, 0x4142);
                e.mem.set_u32(child + 0x4c, name);
                e.register_double(0x00cb_0fa0, |_, a| Ret {
                    eax: u32::from(a[0] != a[1]),
                    ..Ret::default()
                });
                args![parent, name, 1u32-case.word(0), 1u32].to_vec()
            }).run()
            .assert_same();
    }
}
mod hkmonitorstreamanalyzer_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitor_analysis::hkmonitorstreamanalyzer_object;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const BAR_SCALE: u32 = 0x0102_fc70;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;

    const COLOR_MAP_DELETE: u32 = 0x00a2_9680;

    const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;

    const CRT_MEMSET: u32 = 0x00ec_61c0;

    const DEFAULT_TOTAL: u32 = 0x0101_3974;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const FTOL: u32 = 0x00ec_62c0;

    const HUNDRED: u32 = 0x0101_7a40;

    const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;

    const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;

    const LIMIT_UNSET: u32 = 0x0101_2054;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00cb_1280;

    const ONE_DOUBLE: u32 = 0x0101_2070;

    const PRINTF: u32 = 0x00cc_0410;

    const QUARTER: u32 = 0x0102_90b0;

    const SMOOTHING: u32 = 0x0103_c7c8;

    const SMOOTH_LIMIT: u32 = 0x011b_dd84;

    const SNPRINTF: u32 = 0x00cb_0f60;

    const START_UNSET: u32 = 0x010e_a720;

    const STREAM_PUT_CHAR: u32 = 0x00cc_01a0;

    const STREAM_PUT_STRING: u32 = 0x00cc_01c0;

    const STREAM_WRITE: u32 = 0x00cc_0470;

    const STR_CASE_CMP: u32 = 0x00cb_0fe0;

    const STR_CMP: u32 = 0x00cb_0fa0;

    const STR_LEN: u32 = 0x00cb_10d0;

    const TEXT_STREAM_DELETE: u32 = 0x00cc_00e0;

    const TEXT_STREAM_NEW: u32 = 0x00cc_0630;

    const THOUSAND: u32 = 0x0101_7b70;

    const THOUSANDTH: u32 = 0x0101_6978;

    const TICK_THRESHOLD: u32 = 0x0101_712c;

    const TWO_POW_32: u32 = 0x0109_9378;

    const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;

    const ALLOCATE: u32 = 0x4500_0100;

    const FREE_BLOCK: u32 = 0x4500_0101;

    const FREE_DATA: u32 = 0x4500_0102;

    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let new = e.mem.alloc(capacity.max(1) * element);
        if old != 0 && size != 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    fn router_of(e: &mut Engine) -> u32 {
        e.call(MEMORY_ROUTER, &args![]).u32()
    }

    fn text(e: &mut Engine, string: &str) -> u32 {
        let at = e.mem.alloc(string.len() as u32 + 1);
        e.mem.set_cstr(at, string.as_bytes());
        at
    }

    #[test]
    fn the_tag_collector_inserts_each_command_word_and_the_names_inside_commands() {
        Diff::new(entry!(0x00e0_cd20, hkmonitorstreamanalyzer_object::the_tag_collector_inserts_each_command_word_and_the_names_inside_commands(u32, u32, u32))).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, 0x4400_0000);
                let router = e.mem.alloc(0x24);
                for offset in [0xc, 0x10, 0x14] {
                    e.mem.set_u32(router + offset, allocator);
                }
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register(ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register(FREE_BLOCK, |_, _| Ret::default());
                e.register(FREE_DATA, |_, _| Ret::default());
                e.register(PRINTF, |_, _| Ret::default());
                e.register(SNPRINTF, |_, _| Ret::default());
                e.register(MEM_SET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(ARRAY_RESERVE, |e, a| {
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                e.register(ARRAY_RESERVE_MORE, |e, a| {
                    let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                    grow(e, a[1], (capacity * 2).max(4), a[2]);
                    Ret::default()
                });
                e.register(STR_CMP, |e, a| {
                    let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(STR_CASE_CMP, |e, a| {
                    let first = e.mem.cstr(a[0]).to_ascii_lowercase();
                    let second = e.mem.cstr(a[1]).to_ascii_lowercase();
                    Ret {
                        eax: match first.cmp(&second) {
                            std::cmp::Ordering::Less => u32::MAX,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        },
                        ..Ret::default()
                    }
                });
                e.register(0x00dd_eff0, |_, _| Ret::default());
                e.register(STR_LEN, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                e.register(CRT_MEMSET, |e, a| {
                    for at in 0..a[2] {
                        e.mem.set_u8(a[0] + at, a[1] as u8);
                    }
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register(FTOL, |_, a| {
                    let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    Ret {
                        eax: value.trunc() as i64 as u32,
                        ..Ret::default()
                    }
                });
                e.register(EASY_ALLOC, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(8)),
                    ..Ret::default()
                });
                for address in [
                    EASY_FREE,
                    STREAM_WRITE,
                    STREAM_PUT_CHAR,
                    STREAM_PUT_STRING,
                    TEXT_STREAM_NEW,
                    TEXT_STREAM_DELETE,
                    COLOR_MAP_RESERVE,
                    COLOR_MAP_CLEAR,
                    COLOR_MAP_DELETE,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                e.mem.set_f64(HUNDRED, 100.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
                e.mem.set_f64(ONE_DOUBLE, 1.0);
                e.mem.set_f32(LIMIT_UNSET, -1.0);
                e.mem.set_f32(TICK_THRESHOLD, 5.0);
                e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
                e.mem.set_f64(THOUSAND, 1000.0);
                e.mem.set_f64(QUARTER, 0.25);
                e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
                e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
                e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
                e.mem.set_f32(START_UNSET, 1.0e30);
                e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
                e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
                e.mem.set_f64(BAR_SCALE, 20.0);

                let (timer, nested, split) = (text(e, "Tt"), text(e, "Ln"), text(e, "Ss"));
                let (value, skip, stop) = (text(e, "Mv"), text(e, "N"), text(e, "F"));
                e.register(MAP_INSERT, |_, _| Ret::default());
                let stream = e.mem.alloc(0x80);
                let words = [
                    timer, 1, 2, // T
                    nested, 3, 4, split, // L, word 3 is a name too
                    value, 9,    // M
                    skip, // N
                    5,    // below 10
                    stop, // F: inserted, then the walk ends
                    timer, 1, 2,
                ];
                for (i, word) in words.into_iter().enumerate() {
                    e.mem.set_u32(stream + 4 * i as u32, word);
                }
                let router = router_of(e);
                let _allocator = e.mem.u32(router + 0x10);

                args![stream, stream + 4 * 15, 0x66u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkmonitorstreamanalyzer_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitor_analysis::hkmonitorstreamanalyzer_sdk;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const BAR_SCALE: u32 = 0x0102_fc70;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;

    const COLOR_MAP_DELETE: u32 = 0x00a2_9680;

    const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;

    const CRT_MEMSET: u32 = 0x00ec_61c0;

    const DEFAULT_TOTAL: u32 = 0x0101_3974;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const FTOL: u32 = 0x00ec_62c0;

    const HUNDRED: u32 = 0x0101_7a40;

    const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;

    const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;

    const LIMIT_UNSET: u32 = 0x0101_2054;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00cb_1280;

    const ONE_DOUBLE: u32 = 0x0101_2070;

    const PRINTF: u32 = 0x00cc_0410;

    const QUARTER: u32 = 0x0102_90b0;

    const SMOOTHING: u32 = 0x0103_c7c8;

    const SMOOTH_LIMIT: u32 = 0x011b_dd84;

    const SNPRINTF: u32 = 0x00cb_0f60;

    const START_UNSET: u32 = 0x010e_a720;

    const STREAM_PUT_CHAR: u32 = 0x00cc_01a0;

    const STREAM_PUT_STRING: u32 = 0x00cc_01c0;

    const STREAM_WRITE: u32 = 0x00cc_0470;

    const STR_CASE_CMP: u32 = 0x00cb_0fe0;

    const STR_CMP: u32 = 0x00cb_0fa0;

    const STR_LEN: u32 = 0x00cb_10d0;

    const TEXT_STREAM_DELETE: u32 = 0x00cc_00e0;

    const TEXT_STREAM_NEW: u32 = 0x00cc_0630;

    const THOUSAND: u32 = 0x0101_7b70;

    const THOUSANDTH: u32 = 0x0101_6978;

    const TICK_THRESHOLD: u32 = 0x0101_712c;

    const TWO_POW_32: u32 = 0x0109_9378;

    const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;

    const ALLOCATE: u32 = 0x4500_0100;

    const FREE_BLOCK: u32 = 0x4500_0101;

    const FREE_DATA: u32 = 0x4500_0102;

    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let new = e.mem.alloc(capacity.max(1) * element);
        if old != 0 && size != 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    fn text(e: &mut Engine, string: &str) -> u32 {
        let at = e.mem.alloc(string.len() as u32 + 1);
        e.mem.set_cstr(at, string.as_bytes());
        at
    }

    #[test]
    fn the_color_table_finds_a_color_by_name_ignoring_case() {
        Diff::new(entry!(0x00e0_cc90, hkmonitorstreamanalyzer_sdk::the_color_table_finds_a_color_by_name_ignoring_case(Ptr, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        for offset in [0xc, 0x10, 0x14] {
            e.mem.set_u32(router + offset, allocator);
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(PRINTF, |_, _| Ret::default());
        e.register(SNPRINTF, |_, _| Ret::default());
        e.register(MEM_SET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(STR_CASE_CMP, |e, a| {
            let first = e.mem.cstr(a[0]).to_ascii_lowercase();
            let second = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(0x00dd_eff0, |_, _| Ret::default());
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(CRT_MEMSET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                eax: value.trunc() as i64 as u32,
                ..Ret::default()
            }
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(8)),
            ..Ret::default()
        });
        for address in [
            EASY_FREE,
            STREAM_WRITE,
            STREAM_PUT_CHAR,
            STREAM_PUT_STRING,
            TEXT_STREAM_NEW,
            TEXT_STREAM_DELETE,
            COLOR_MAP_RESERVE,
            COLOR_MAP_CLEAR,
            COLOR_MAP_DELETE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.set_f64(HUNDRED, 100.0);
        e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
        e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
        e.mem.set_f64(ONE_DOUBLE, 1.0);
        e.mem.set_f32(LIMIT_UNSET, -1.0);
        e.mem.set_f32(TICK_THRESHOLD, 5.0);
        e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
        e.mem.set_f64(THOUSAND, 1000.0);
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
        e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
        e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
        e.mem.set_f32(START_UNSET, 1.0e30);
        e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
        e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
        e.mem.set_f64(BAR_SCALE, 20.0);

        let table = e.mem.alloc(0x18);
        let entries = e.mem.alloc(16);
        let alpha = text(e, "Alpha");
        let beta = text(e, "Beta");

        e.mem.set_u32(entries, alpha | 1);
        e.mem.set_u32(entries + 4, 0x11);
        e.mem.set_u32(entries + 8, beta);
        e.mem.set_u32(entries + 12, 0x22);
        e.mem.set_u32(table + 8, entries);
        e.mem.set_u32(table + 0xc, 2);
        e.mem.set_u32(table + 0x14, 0x99);
        let wanted = text(e, if case.word(0)==0 {"beta"} else {"alpha"});
args![table, wanted].to_vec()
}).run().assert_same();
    }
}
mod hkmonitorstreamanalyzer_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::monitor_analysis::hkmonitorstreamanalyzer_service;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const BAR_SCALE: u32 = 0x0102_fc70;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;

    const COLOR_MAP_DELETE: u32 = 0x00a2_9680;

    const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;

    const CRT_MEMSET: u32 = 0x00ec_61c0;

    const DEFAULT_TOTAL: u32 = 0x0101_3974;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const FTOL: u32 = 0x00ec_62c0;

    const HUNDRED: u32 = 0x0101_7a40;

    const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;

    const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;

    const LIMIT_UNSET: u32 = 0x0101_2054;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00cb_1280;

    const ONE_DOUBLE: u32 = 0x0101_2070;

    const PRINTF: u32 = 0x00cc_0410;

    const QUARTER: u32 = 0x0102_90b0;

    const SMOOTHING: u32 = 0x0103_c7c8;

    const SMOOTH_LIMIT: u32 = 0x011b_dd84;

    const SNPRINTF: u32 = 0x00cb_0f60;

    const START_UNSET: u32 = 0x010e_a720;

    const STREAM_PUT_CHAR: u32 = 0x00cc_01a0;

    const STREAM_PUT_STRING: u32 = 0x00cc_01c0;

    const STREAM_WRITE: u32 = 0x00cc_0470;

    const STR_CASE_CMP: u32 = 0x00cb_0fe0;

    const STR_CMP: u32 = 0x00cb_0fa0;

    const STR_LEN: u32 = 0x00cb_10d0;

    const TEXT_STREAM_DELETE: u32 = 0x00cc_00e0;

    const TEXT_STREAM_NEW: u32 = 0x00cc_0630;

    const THOUSAND: u32 = 0x0101_7b70;

    const THOUSANDTH: u32 = 0x0101_6978;

    const TICK_THRESHOLD: u32 = 0x0101_712c;

    const TWO_POW_32: u32 = 0x0109_9378;

    const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;

    const ALLOCATE: u32 = 0x4500_0100;

    const FREE_BLOCK: u32 = 0x4500_0101;

    const FREE_DATA: u32 = 0x4500_0102;

    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let new = e.mem.alloc(capacity.max(1) * element);
        if old != 0 && size != 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    const CHILDREN: u32 = 0x30;

    const NODE_SIZE: u32 = 0x58;

    const NOT_OWNED: u32 = 0x8000_0000;

    fn router_of(e: &mut Engine) -> u32 {
        e.call(MEMORY_ROUTER, &args![]).u32()
    }

    #[test]
    fn hk_monitor_stream_analyzer_print_by_type_info_destructor() {
        Diff::new(entry!(0x00e1_0930, hkmonitorstreamanalyzer_service::hk_monitor_stream_analyzer_print_by_type_info_destructor(Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        for offset in [0xc, 0x10, 0x14] {
            e.mem.set_u32(router + offset, allocator);
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(PRINTF, |_, _| Ret::default());
        e.register(SNPRINTF, |_, _| Ret::default());
        e.register(MEM_SET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(STR_CASE_CMP, |e, a| {
            let first = e.mem.cstr(a[0]).to_ascii_lowercase();
            let second = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(0x00dd_eff0, |_, _| Ret::default());
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(CRT_MEMSET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                eax: value.trunc() as i64 as u32,
                ..Ret::default()
            }
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(8)),
            ..Ret::default()
        });
        for address in [
            EASY_FREE,
            STREAM_WRITE,
            STREAM_PUT_CHAR,
            STREAM_PUT_STRING,
            TEXT_STREAM_NEW,
            TEXT_STREAM_DELETE,
            COLOR_MAP_RESERVE,
            COLOR_MAP_CLEAR,
            COLOR_MAP_DELETE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.set_f64(HUNDRED, 100.0);
        e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
        e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
        e.mem.set_f64(ONE_DOUBLE, 1.0);
        e.mem.set_f32(LIMIT_UNSET, -1.0);
        e.mem.set_f32(TICK_THRESHOLD, 5.0);
        e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
        e.mem.set_f64(THOUSAND, 1000.0);
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
        e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
        e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
        e.mem.set_f32(START_UNSET, 1.0e30);
        e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
        e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
        e.mem.set_f64(BAR_SCALE, 20.0);

        e.register(0x00dd_eff0, |_, _| Ret::default());
        let owned = e.mem.alloc(NODE_SIZE * 2);
        let borrowed = e.mem.alloc(NODE_SIZE);
        for node in [owned, owned + NODE_SIZE, borrowed] {
            e.mem.set_u32(node + CHILDREN + 8, NOT_OWNED);
        }

        let info = e.mem.alloc(0x80);
        e.mem.set_u32(info + 0x64, owned);
        e.mem.set_u32(info + 0x68, 2);
        e.mem.set_u32(info + 0x6c, 2);
        e.mem.set_u32(info + 0x58, borrowed);
        e.mem.set_u32(info + 0x5c, 1);
        e.mem.set_u32(info + 0x60, (1+case.word(0)) | NOT_OWNED);
        e.mem.set_u32(info + CHILDREN + 8, NOT_OWNED);
        let router = router_of(e);
        let _allocator = e.mem.u32(router + 0x14);

args![info].to_vec()
}).run().assert_same();
    }
}
