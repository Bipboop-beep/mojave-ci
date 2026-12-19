//! Differential fixtures for Havok hinge constraints and the malleable constraint.
use engine as _;
mod bhkhingeconstraint_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::hinge_constraints::bhkhingeconstraint_link;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub(crate) const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;

    pub(crate) const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;

    pub(crate) const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;

    pub(crate) const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;

    pub(crate) const CONSTRAINT_ADOPT_CINFO: u32 = 0x00c8_9c80;

    pub(crate) const CONSTRAINT_CONSTRUCT: u32 = 0x00c8_7c30;

    pub(crate) const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;

    pub(crate) const CONSTRAINT_COUNT: u32 = 0x0126_8188;

    pub(crate) const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;

    const HINGE_COUNT: u32 = 0x0126_8434;

    pub(crate) fn constraint_doubles(e: &mut Engine, counters: &[u32]) {
        e.map(CONSTRAINT_COUNT, 4);
        for &counter in counters {
            e.map(counter, 4);
        }
        for addr in [
            CONSTRAINT_CONSTRUCT,
            CONSTRAINT_DESTRUCT,
            CONSTRAINT_COPY_MEMBERS,
            CONSTRAINT_ADOPT_CINFO,
            CINFO_LOAD_BINARY,
            CINFO_SAVE_BINARY,
            CINFO_CLONE_DATA,
            CINFO_GET_VIEWER_STRINGS,
            SERIALIZABLE_KILL,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
    }

    pub(crate) const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;

    pub(crate) fn holder_with_data(e: &mut Engine, size: u32) -> (u32, u32) {
        let holder = e.mem.alloc(0x20);
        let data = e.mem.alloc(size);
        for offset in (0..size).step_by(4) {
            e.mem.set_u32(data + offset, offset / 4 + 1);
        }
        e.mem.set_u32(holder + 4, data);
        (holder, data)
    }

    pub(crate) fn allocator_doubles(e: &mut Engine) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 4, 0x0900_0f04);
        e.mem.set_u32(vtable + 8, 0x0900_0f08);
        e.map(ROUTER_CELL, 4);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| Ret {
            eax: e.mem.u32(ROUTER_CELL),
            ..Ret::default()
        });
        e.register(0x0900_0f04, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 8),
            ..Ret::default()
        });
        e.register(0x0900_0f08, |_, _| Ret::default());
        e.register(HEAP_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 0x20) + 3,
            ..Ret::default()
        });
        e.register(CLONE_LOCK, |_, _| Ret::default());
        e.register(CLONE_UNLOCK, |_, _| Ret::default());
    }

    const ROUTER_CELL: u32 = 0x0900_0f00;

    pub(crate) const CLONE_LOCK: u32 = 0x00c8_76f0;

    pub(crate) const CLONE_UNLOCK: u32 = 0x00c8_7700;

    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    const HINGE_DATA_CONSTRUCT: u32 = 0x00cb_e7b0;

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    pub(crate) fn strings_header(e: &mut Engine, size: u16, capacity: u16, step: u16) -> u32 {
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, step);
        strings
    }

    pub(crate) fn viewer_doubles(e: &mut Engine) {
        e.register(NI_GET_VIEWER_STRING, |_, a| Ret {
            eax: 0x7000 + a[0],
            ..Ret::default()
        });
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |e, a| {
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0x20 + 4 * a[1], text);
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
    }

    pub(crate) const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

    pub(crate) const STRINGS_SET_AT: u32 = 0x0096_ae90;

    pub(crate) const VECTOR_TO_POINT: u32 = 0x004a_3970;

    #[test]
    fn factory_builds_a_hinge_constraint_or_nothing() {
        Diff::new(entry!(0x00cb_dae0, bhkhingeconstraint_link::factory_builds_a_hinge_constraint_or_nothing() -> u32)).goes_by_address(&[0x00c8_7c30, 0x00aa_13e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        constraint_doubles(e, &[HINGE_COUNT]);
        allocator_doubles(e);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_hinge_constraint_create_clone() {
        Diff::new(entry!(0x00cb_dd60, bhkhingeconstraint_link::bhk_hinge_constraint_create_clone(Ptr, u32) -> u32)).goes_by_address(&[0x00c8_76f0,0x00c8_7c30,0x00c8_7700, 0x00aa_13e0, 0x00c8_9730]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        constraint_doubles(e, &[HINGE_COUNT]);
        allocator_doubles(e);
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        for address in [
            HINGE_DATA_CONSTRUCT,
            CONSTRAINT_COPY_MEMBERS,
            MEMORY_MANAGER_ALLOCATE,
        ] {
            let seen = seen.clone();
            e.register_double(address, move |e, _| {
                let tls = e.tls();
                seen.borrow_mut().push(e.mem.u32(tls + SCOPE_WORD));
                Ret {
                    eax: e.mem.alloc(0x20),
                    ..Ret::default()
                }
            });
        }
        let this = e.mem.alloc(0x20);
        let _created = e.mem.alloc(4);
        let tls = e.tls();
        e.mem.set_u32(tls + SCOPE_WORD, 6);
        e.call(0x00cb_dcb0, &args![this]);
args![this, 0x1234u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_hinge_constraint_cinfo_get_viewer_strings() {
        Diff::new(entry!(
            0x00cb_df80,
            bhkhingeconstraint_link::hk_hinge_constraint_cinfo_get_viewer_strings(Ptr, u32)
        ))
        .goes_by_address(&[0x004a_3970, 0x0096_ae90, 0x00c8_a560])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            constraint_doubles(e, &[]);
            viewer_doubles(e);
            e.register(VECTOR_TO_POINT, |_, _| Ret::default());
            e.register(NI_POINT3_GET_VIEWER_STRING, |_, a| Ret {
                eax: 0x8000 + a[1],
                ..Ret::default()
            });
            let (holder, _data) = holder_with_data(e, 0xb0);
            let strings = strings_header(e, 0, 8, 2);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 6);
            args![holder, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkhingelimitsconstraint_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::hinge_constraints::bhkhingelimitsconstraint_link;
    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const LIMITS_COUNT: u32 = 0x0126_8630;

    pub(crate) fn constraint_doubles(e: &mut Engine, counters: &[u32]) {
        e.map(CONSTRAINT_COUNT, 4);
        for &counter in counters {
            e.map(counter, 4);
        }
        for addr in [
            CONSTRAINT_CONSTRUCT,
            CONSTRAINT_DESTRUCT,
            CONSTRAINT_COPY_MEMBERS,
            CONSTRAINT_ADOPT_CINFO,
            CINFO_LOAD_BINARY,
            CINFO_SAVE_BINARY,
            CINFO_CLONE_DATA,
            CINFO_GET_VIEWER_STRINGS,
            SERIALIZABLE_KILL,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
    }

    pub(crate) const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;

    pub(crate) const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;

    pub(crate) const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;

    pub(crate) const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;

    pub(crate) const CONSTRAINT_ADOPT_CINFO: u32 = 0x00c8_9c80;

    pub(crate) const CONSTRAINT_CONSTRUCT: u32 = 0x00c8_7c30;

    pub(crate) const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;

    pub(crate) const CONSTRAINT_COUNT: u32 = 0x0126_8188;

    pub(crate) const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;

    pub(crate) const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;

    pub(crate) fn allocator_doubles(e: &mut Engine) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 4, 0x0900_0f04);
        e.mem.set_u32(vtable + 8, 0x0900_0f08);
        e.map(ROUTER_CELL, 4);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| Ret {
            eax: e.mem.u32(ROUTER_CELL),
            ..Ret::default()
        });
        e.register(0x0900_0f04, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 8),
            ..Ret::default()
        });
        e.register(0x0900_0f08, |_, _| Ret::default());
        e.register(HEAP_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1] + 0x20) + 3,
            ..Ret::default()
        });
        e.register(CLONE_LOCK, |_, _| Ret::default());
        e.register(CLONE_UNLOCK, |_, _| Ret::default());
    }

    const ROUTER_CELL: u32 = 0x0900_0f00;

    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    const LIMITS_DATA_CONSTRUCT: u32 = 0x00d5_2fc0;

    pub(crate) fn holder_with_data(e: &mut Engine, size: u32) -> (u32, u32) {
        let holder = e.mem.alloc(0x20);
        let data = e.mem.alloc(size);
        for offset in (0..size).step_by(4) {
            e.mem.set_u32(data + offset, offset / 4 + 1);
        }
        e.mem.set_u32(holder + 4, data);
        (holder, data)
    }

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    pub(crate) fn strings_header(e: &mut Engine, size: u16, capacity: u16, step: u16) -> u32 {
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, step);
        strings
    }

    pub(crate) fn viewer_doubles(e: &mut Engine) {
        e.register(NI_GET_VIEWER_STRING, |_, a| Ret {
            eax: 0x7000 + a[0],
            ..Ret::default()
        });
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |e, a| {
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0x20 + 4 * a[1], text);
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
    }

    pub(crate) const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

    pub(crate) const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

    pub(crate) const STRINGS_SET_AT: u32 = 0x0096_ae90;

    pub(crate) const VECTOR_TO_POINT: u32 = 0x004a_3970;

    #[test]
    fn factory_builds_a_constraint_or_nothing() {
        Diff::new(entry!(0x00cc_8520, bhkhingelimitsconstraint_link::factory_builds_a_constraint_or_nothing() -> u32)).goes_by_address(&[0x00c8_7c30, 0x00aa_13e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        constraint_doubles(e, &[LIMITS_COUNT]);
        allocator_doubles(e);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_hinge_limits_constraint_cinfo_create_data() {
        Diff::new(entry!(0x00cc_86c0, bhkhingelimitsconstraint_link::hk_hinge_limits_constraint_cinfo_create_data(Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        constraint_doubles(e, &[]);
        allocator_doubles(e);
        e.register(LIMITS_DATA_CONSTRUCT, |_, a| Ret {
            eax: a[0] + 0x10,
            ..Ret::default()
        });
        let holder = e.mem.alloc(0x20);
        let tls = e.tls();
        e.mem.set_u32(tls + SCOPE_WORD, 6);
args![holder].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_hinge_limits_constraint_create_clone() {
        Diff::new(entry!(0x00cc_8770, bhkhingelimitsconstraint_link::bhk_hinge_limits_constraint_create_clone(Ptr, u32) -> u32)).goes_by_address(&[0x00c8_76f0,0x00c8_7c30,0x00c8_7700, 0x00aa_13e0, 0x00c8_9730]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        constraint_doubles(e, &[LIMITS_COUNT]);
        allocator_doubles(e);
        let this = e.mem.alloc(0x10);
        let tls = e.tls();
        e.mem.set_u32(tls + SCOPE_WORD, 6);
args![this, 0x1234u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_hinge_limits_constraint_cinfo_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_8ad0,
            bhkhingelimitsconstraint_link::hk_hinge_limits_constraint_cinfo_get_viewer_strings(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x004a_3970, 0x0096_ae90, 0x00c8_a560])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            constraint_doubles(e, &[]);
            viewer_doubles(e);
            e.register(VECTOR_TO_POINT, |_, _| Ret::default());
            e.register(NI_POINT3_GET_VIEWER_STRING, |_, a| Ret {
                eax: 0x8000 + a[1],
                ..Ret::default()
            });
            e.register(NI_GET_VIEWER_STRING_FLOAT, |_, a| Ret {
                eax: 0x9000 + a[0],
                ..Ret::default()
            });
            let (holder, data) = holder_with_data(e, 0xa0);
            e.mem.set_u32(data + 0x84, 0x7f80_0001);
            let strings = strings_header(e, 0, 8, 2);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 6);
            args![holder, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhklimitedhingeconstraint_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::hinge_constraints::bhklimitedhingeconstraint_object;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;

    const APPLY_SCALE: u32 = 0x00cb_d9e0;

    const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;

    const DATA_CONSTRUCT: u32 = 0x00cb_9090;

    const DATA_SIZE: u32 = 0xe0;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SCOPE_WORD: u32 = 0x2b4;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    fn source_data(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(DATA_SIZE);
        for word in 0..(DATA_SIZE / 4) {
            e.mem.set_u32(data + word * 4, 0x1000 + word);
        }
        e.mem.set_u32(data + 0xb0, 0);
        e.mem.set_f32(data + 0xbc, 1.5);
        e.mem.set_u32(data + 0xc4, 0x7f80_0001);
        data
    }

    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;

    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;

    const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;

    fn constraint(e: &mut Engine, hk_object: u32, info: u32) -> u32 {
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, hk_object);
        e.mem.set_u32(this + 0xc, info);
        let table = e.mem.alloc(0xc0);
        e.mem.set_u32(this, table);
        this
    }

    const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;

    const DEFAULT_MAX_FRICTION: u32 = 0x0101_6410;

    pub(crate) fn stream_fixture(e: &mut Engine, log: &Calls) -> u32 {
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(io + 8, 0x0900_0008);
        e.mem.set_u32(io + 0xc, 0x0900_000c);
        let reader = Rc::clone(log);
        e.register_double(0x0900_0008, move |e, a| {
            reader.borrow_mut().push((0x0900_0008, a.to_vec()));
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, 0x10 + i as u8);
            }
            ret(a[2])
        });
        let writer = Rc::clone(log);
        e.register_double(0x0900_000c, move |_, a| {
            writer.borrow_mut().push((0x0900_000c, a.to_vec()));
            ret(a[2])
        });
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u8(stream + 0x1e4, 1);
        e.mem.set_u8(stream + 0x1e5, 1);
        stream
    }

    const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;

    const DEGREES_FACTOR: u32 = 0x0102_f248;

    const POINT_FROM_VECTOR: u32 = 0x004a_3970;

    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

    const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

    #[test]
    fn clone_data_copies_the_blocks_and_the_floats() {
        Diff::new(entry!(
            0x00ca_a250,
            bhklimitedhingeconstraint_object::clone_data_copies_the_blocks_and_the_floats(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_a1b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let data = source_data(e);
            let cinfo = e.mem.alloc(0x14);
            e.mem.set_u32(cinfo + 4, data);
            let target = e.mem.alloc(DATA_SIZE);
            let info = e.mem.alloc(0x20);
            e.mem.set_f32(info + 0x10, 1.0);
            let log: Calls = Rc::default();
            record(e, APPLY_SCALE, 0, &log);
            record(e, CINFO_CLONE_DATA, 0, &log);
            record(e, DATA_CONSTRUCT, 0, &log);
            args![cinfo, target, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_limited_hinge_constraint_create_clone() {
        Diff::new(entry!(0x00ca_a4a0, bhklimitedhingeconstraint_object::bhk_limited_hinge_constraint_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30, 0x00aa_13e0, 0x00c8_76f0, 0x00c8_7700, 0x00c8_9730]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                e.map(0x0126_8000, 0x1000);
                let clone = e.mem.alloc(0x10);
                let data = e.mem.alloc(DATA_SIZE);
                e.mem.set_u32(data + 0xb0, 1);
                let hk_object = e.mem.alloc(0x20);
                e.mem.set_u32(hk_object + 0xc, data);
                let this = constraint(e, hk_object, 0);
                let table = e.mem.u32(this);
                e.mem.set_u32(table + 0xb4, 0x0900_00b4);
                let cinfo_object = e.mem.alloc(0x14);
                let cinfo_table = e.mem.alloc(0x10);
                e.mem.set_u32(cinfo_object, cinfo_table);
                e.mem.set_u32(cinfo_table + 4, 0x0900_0104);
                let log: Calls = Rc::default();
                record(e, CLONE_CRIT_LOCK, 0, &log);
                record(e, CLONE_CRIT_UNLOCK, 0, &log);
                record(e, ALLOCATE, clone, &log);
                record(e, REF_OBJECT_CONSTRUCT, 0, &log);
                record(e, CONSTRAINT_COPY_MEMBERS, 0, &log);
                record(e, 0x0900_00b4, cinfo_object + 4, &log);
                record(e, 0x0900_0104, 0, &log);
                args![this, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn load_binary_reads_the_blocks_and_defaults_a_zero_friction() {
        Diff::new(entry!(0x00ca_a6a0, bhklimitedhingeconstraint_object::load_binary_reads_the_blocks_and_defaults_a_zero_friction(Ptr, u32)))
            .family_with_doubles(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                let stream = stream_fixture(e, &log);
                let _io = e.mem.u32(stream + 0x24c);
                record(e, CINFO_LOAD_BINARY, 0, &log);
                e.map(0x0101_6000, 0x1000);
                e.set_global(DEFAULT_MAX_FRICTION, 0x42c8_0000u32);
                let data = e.mem.alloc(DATA_SIZE);
                let cinfo = e.mem.alloc(0x14);
                e.mem.set_u32(cinfo + 4, data);
                e.mem.set_u32(stream + 4, 0x1d);
                args![cinfo, stream].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn get_viewer_strings_lists_the_points_angles_and_motor_state() {
        Diff::new(entry!(0x00ca_a960, bhklimitedhingeconstraint_object::get_viewer_strings_lists_the_points_angles_and_motor_state(Ptr, u32)))

            .goes_by_address(&[0x004a_3970, 0x0096_ae90, 0x00a5_9af0, 0x00a7_d550, 0x00a7_d5e0, 0x00c8_a560])

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                e.map(0x0102_f000, 0x1000);
                e.set_global(DEGREES_FACTOR, 57.0f64);
                let data = e.mem.alloc(DATA_SIZE);
                e.mem.set_f32(data + 0xc4, 2.0);
                e.mem.set_f32(data + 0xc8, 3.0);
                e.mem.set_f32(data + 0xbc, 4.0);
                e.mem.set_f32(data + 0xac, 0.5);
                e.mem.set_u8(data + 0xa2, 1);
                let cinfo = e.mem.alloc(0x14);
                e.mem.set_u32(cinfo + 4, data);
                let strings = e.mem.alloc(0x10);
                e.mem.set_u16(strings + 8, 64);
                let log: Calls = Rc::default();
                record(e, CINFO_GET_VIEWER_STRINGS, 0, &log);
                record(e, POINT_FROM_VECTOR, 0, &log);
                record(e, POINT_GET_VIEWER_STRING, 0x3000, &log);
                record(e, VIEWER_STRING_FLOAT, 0x3001, &log);
                record(e, VIEWER_STRING_TEXT, 0x3002, &log);
                e.register_double(STRINGS_SET_AT, |e, a| {
                    let text = e.mem.u32(a[2]);
                    e.mem.set_u32(0x0900_1000 + 4 * a[1], text);
                    let size = e.mem.u16(a[0] + 0xa);
                    e.mem.set_u16(a[0] + 0xa, size + 1);
                    Ret::default()
                });
                e.map(0x0900_1000, 0x100);
                args![cinfo, strings].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkmalleableconstraint_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::hinge_constraints::bhkmalleableconstraint_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const DATA_SIZE: u32 = 0xe0;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    fn cinfo_with_data(e: &mut Engine, wrapped: u32, strength: u32) -> (u32, u32) {
        let data = e.mem.alloc(DATA_SIZE);
        e.mem.set_u32(data + 0xc, wrapped);
        e.mem.set_u32(data + 0x1c, strength);
        let cinfo = e.mem.alloc(0x14);
        e.mem.set_u32(cinfo + 4, data);
        (cinfo, data)
    }

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;

    const CINFO_SET_DATA: u32 = 0x00c8_9ac0;

    const MANAGER_GET_INFO: u32 = 0x00cf_4840;

    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn hk_malleable_constraint_cinfo_get_viewer_strings() {
        Diff::new(entry!(
            0x00ca_a010,
            bhkmalleableconstraint_object::hk_malleable_constraint_cinfo_get_viewer_strings(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x0096_ae90, 0x00c8_9ac0, 0x00c8_a560, 0x00cf_4840])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, CINFO_GET_VIEWER_STRINGS, 0, &log);
            record(e, VIEWER_STRING_FLOAT, 0x3000, &log);
            record(e, CINFO_SET_DATA, 0, &log);
            record(e, 0x0900_0030, 0, &log);
            record(e, 0x0900_0034, 0, &log);
            record(e, 0x0900_0038, 6, &log);
            let helper = vobject(e, 0x20, &[(0x14, 0x0900_0030), (0, 0x0900_0034)]);
            record(e, MANAGER_GET_INFO, helper, &log);
            e.register_double(STRINGS_SET_AT, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(0x0900_1000 + 4 * a[1], text);
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            e.map(0x0900_1000, 0x100);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 8);
            let wrapped = vobject(e, 0x20, &[(0x20, 0x0900_0038)]);
            let (cinfo, _) = cinfo_with_data(e, wrapped, 0x7f80_0001);
            args![cinfo, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}
