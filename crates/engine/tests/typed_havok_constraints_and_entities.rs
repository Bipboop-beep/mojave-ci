//! Differential fixtures for Havok constraints, entities and geometry helpers.
use engine as _;
mod bhkforcecontroller_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkforcecontroller_agent;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const BASE_CONSTRUCT: u32 = 0x00a6_d220;

    const CONTROLLER_VTABLE: u32 = 0x010c_8a2c;

    const DEFAULT_VECTOR: u32 = 0x0126_7e30;

    const FIND_CONTROLLER: u32 = 0x00a5_c570;

    const GET_MAGNITUDE: u32 = 0x0062_ab20;

    const IS_KIND_OF: u32 = 0x0065_3290;

    const MAGNITUDE_FACTOR: u32 = 0x011b_1d3c;

    const SPEED_FACTOR: u32 = 0x0101_de30;

    const STORED_LIMIT: u32 = 0x0101_df44;

    const STORED_STEP: u32 = 0x0101_5f5c;

    fn add_force_doubles(e: &mut Engine) {
        allocator_doubles(e);
        e.register(BASE_CONSTRUCT, |_, _| Ret::default());
        e.register(IS_KIND_OF, |e, _| Ret {
            eax: e.mem.u32(0x0900_1000),
            ..Ret::default()
        });
        e.register_double(GET_MAGNITUDE, |_, _| Ret {
            st0: 4.0,
            ..Ret::default()
        });
        e.register(0x0900_0098, |_, _| Ret::default());
        e.register(0x0900_008c, |_, _| Ret::default());
        e.map(CONTROLLER_VTABLE, 0x100);
        e.mem.set_u32(CONTROLLER_VTABLE + 0x98, 0x0900_0098);
        e.mem.set_u32(CONTROLLER_VTABLE + 0x8c, 0x0900_008c);
        e.map(0x0900_1000, 4);
        e.map(DEFAULT_VECTOR, 0x10);
        constant(e, MAGNITUDE_FACTOR, 0.5);
        constant(e, STORED_LIMIT, 0.25);
        constant(e, STORED_STEP, 3.0);
        e.map(SPEED_FACTOR, 8);
        e.mem.set_f64(SPEED_FACTOR, 0.75);
    }

    fn force_node(e: &mut Engine) -> u32 {
        let node = e.mem.alloc(0x40);
        let inner = e.mem.alloc(0x10);
        let cast = e.mem.alloc(0x30);
        let holder = e.mem.alloc(0x20);
        let source = e.mem.alloc(0x200);
        e.mem.set_u32(node + 0x1c, inner);
        e.mem.set_u32(cast + 0x10, holder);
        e.mem.set_u32(holder + 8, source);
        e.mem.set_f32(source + 0x194, 2.0);
        e.mem.set_u32(0x0900_1000, cast);
        node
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
        const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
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

    fn constant(e: &mut Engine, address: u32, value: f32) {
        e.map(address, 8);
        e.mem.set_f32(address, value);
    }

    const ROUTER_CELL: u32 = 0x0900_0f00;

    #[test]
    fn first_add_force_creates_a_controller_and_stores_the_scaled_vector() {
        Diff::new(entry!(0x00cb_9320, bhkforcecontroller_agent::first_add_force_creates_a_controller_and_stores_the_scaled_vector(u32, u32, u32)))
    .goes_by_address(&[0x0062_ab20])
.goes_by_address(&[0x0065_3290, 0x00a6_d220]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        add_force_doubles(e);
        e.register(FIND_CONTROLLER, |_, _| Ret::default());
        let node = force_node(e);
        let vector = e.mem.alloc(0x20);
        for lane in 0..4 {
            e.mem.set_f32(vector + 4 * lane, 1.0 + lane as f32);
        }
args![node, vector, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn second_add_force_uses_the_other_lane_formula_and_the_limit_argument() {
        Diff::new(entry!(0x00cb_94a0, bhkforcecontroller_agent::second_add_force_uses_the_other_lane_formula_and_the_limit_argument(u32, u32, f32)))
    .goes_by_address(&[0x0062_ab20])
.goes_by_address(&[0x0065_3290, 0x00a5_c570, 0x00a6_d220]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        add_force_doubles(e);
        e.register(FIND_CONTROLLER, |_, _| Ret::default());
        let node = force_node(e);
        let vector = e.mem.alloc(0x20);
        for lane in 0..4 {
            e.mem.set_f32(vector + 4 * lane, 1.0 + lane as f32);
        }
        let tls = e.tls();
        e.mem.set_u32(tls + SCOPE_WORD, 9);
args![node, vector, 0.125f32].to_vec()
}).run().assert_same();
    }
}
mod bhkdashpotaction_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkdashpotaction_dispatch;
    fn quiet(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register(*addr, |_, _| Ret::default());
        }
    }

    const BINARY_ACTION_COPY_CINFO: u32 = 0x00c8_a800;

    const DEFAULT_VECTOR_FLOAT: u32 = 0x0101_1d78;

    const VECTOR_ASSIGN: u32 = 0x004b_4db0;

    fn action(e: &mut Engine) -> u32 {
        let this = object(
            e,
            &[
                (0xb4, 0x0900_0100),
                (0xd0, 0x0900_0101),
                (0x8c, 0x0900_0103),
                (0xbc, 0x0900_0104),
            ],
        );
        e.register(0x0900_0100, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0xc),
            ..Ret::default()
        });
        quiet(e, &[0x0900_0101, 0x0900_0103, 0x0900_0104]);
        this
    }

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x200);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn bhk_dashpot_action_copy_cinfo() {
        Diff::new(entry!(
            0x00cc_3a50,
            bhkdashpotaction_dispatch::bhk_dashpot_action_copy_cinfo(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_a800])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(DEFAULT_VECTOR_FLOAT, 4);
            e.mem.set_u32(DEFAULT_VECTOR_FLOAT, 0x3f00_0000);
            quiet(e, &[BINARY_ACTION_COPY_CINFO]);

            e.register(VECTOR_ASSIGN, |e, a| {
                let at = e.mem.u32(a[0] + 0x40);
                e.mem.set_u32(a[0] + 0x44 + 8 * at, e.mem.u32(a[1]));
                e.mem.set_u32(a[0] + 0x48 + 8 * at, e.mem.u32(a[1] + 12));
                e.mem.set_u32(a[0] + 0x40, at + 1);
                Ret::default()
            });
            let this = action(e);
            let havok = e.mem.alloc(0x60);
            for i in 0..8u32 {
                e.mem.set_u32(havok + 0x20 + 4 * i, 0x100 + i);
            }
            e.mem.set_u32(havok + 0x40, 0x7f80_0001);
            e.mem.set_u32(havok + 0x44, 0x3f80_0000);
            e.mem.set_u32(this + 8, havok);
            let cinfo = e.mem.alloc(0x100);

            args![this, cinfo].to_vec()
        })
        .goes_by_address(&[0x004b_4db0])
        .run()
        .assert_same();
    }
}
mod bhkentity_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkentity_group;
    use engine_typed::havok::constraints_and_entities::BhkEntity;
    use engine_typed::havok::HAVOK;
    pub(crate) const WORLD_OBJECT_LOAD_BINARY: u32 = 0x00c8_5f20;

    pub(crate) const WORLD_OBJECT_SAVE_BINARY: u32 = 0x00c8_6060;

    const ENTITY_IS_ACTIVE: u32 = 0x00c9_bff0;

    const ENTITY_RTTI: u32 = 0x0126_8200;

    pub(crate) const FORMAT_TEXT: u32 = 0x0040_6d00;

    pub(crate) const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    pub(crate) const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;

    pub(crate) const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    pub(crate) const STRINGS_GROW: u32 = 0x0096_ad30;

    pub(crate) const STRINGS_SET_AT: u32 = 0x0096_ae90;

    pub(crate) const WORLD_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00c8_6190;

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

    #[test]
    fn bhk_entity_load_binary() {
        Diff::new(entry!(
            0x00c9_d4f0,
            bhkentity_group::bhk_entity_load_binary(Ptr<BhkEntity>, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(WORLD_OBJECT_LOAD_BINARY, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x40);
            e.register(0x0900_00b4, |e, a| {
                assert_eq!(e.mem.u32(a[1]), 0x0900_3000);
                Ret {
                    eax: e.mem.u32(0x0900_1000),
                    ..Ret::default()
                }
            });
            e.map(0x0900_1000, 4);
            e.mem.set_u32(0x0900_1000, cinfo);
            let this = e.mem.alloc(0x14);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0xb4, 0x0900_00b4);
            let stream = 0x0900_3000;
            e.map(stream, 0x200);
            e.mem.set_u16(cinfo + 0x1a, 0x1234);
            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_entity_save_binary() {
        Diff::new(entry!(
            0x00c9_d530,
            bhkentity_group::bhk_entity_save_binary(Ptr<BhkEntity>, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let cinfo = e.mem.alloc(0x40);
            e.map(0x0900_1000, 4);
            e.mem.set_u32(0x0900_1000, cinfo);
            e.register(0x0900_00b4, |e, _| Ret {
                eax: e.mem.u32(0x0900_1000),
                ..Ret::default()
            });
            e.register(WORLD_OBJECT_SAVE_BINARY, |e, _| {
                let cinfo = e.mem.u32(0x0900_1000);
                let seen = e.mem.u16(cinfo + 0x1a);
                e.mem.set_u16(cinfo + 0x30, seen);
                Ret::default()
            });
            let this = e.mem.alloc(0x14);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0xb4, 0x0900_00b4);
            let stream = e.mem.alloc(0x200);
            e.mem.set_u16(cinfo + 0x1a, 0x1234);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_entity_get_viewer_strings() {
        Diff::new(entry!(
            0x00c9_d6b0,
            bhkentity_group::bhk_entity_get_viewer_strings(Ptr<BhkEntity>, u32)
        ))
        .goes_by_address(&[
            0x00c9_bff0,
            0x0096_ae90,
            0x00a7_d330,
            0x00a7_d5e0,
            0x00c8_6190,
        ])
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            viewer_doubles(e);
            e.register(WORLD_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(NI_GET_VIEWER_STRING_BOOL, |_, a| Ret {
                eax: 0x8000 + a[1],
                ..Ret::default()
            });
            let active = if case.word(0) == 0 { 2 } else { 0 };
            e.register_double(ENTITY_IS_ACTIVE, move |e, a| {
                e.mem.set_u8(a[1], active);
                Ret::default()
            });
            e.register(FORMAT_TEXT, |e, a| {
                e.mem.set_cstr(a[0], b"0xFEEDBEEF");
                Ret::default()
            });
            e.register(NI_GET_VIEWER_STRING_TEXT, |e, a| Ret {
                eax: a[1] + e.mem.u8(a[1]) as u32,
                ..Ret::default()
            });
            e.map(ENTITY_RTTI, 4);
            e.mem.set_u32(ENTITY_RTTI, 0x300);
            let this = e.mem.alloc(0x14);
            if case.word(0) == 0 {
                let entity = e.mem.alloc(0x220);
                e.mem.set_u32(this + 8, entity);
                e.mem.set_u8(entity + 0xe8, 5);
                e.mem.set_u32(entity + 0xcc, 0xfeed_beef);
            }
            let strings = strings_header(e, 1, 4, 2);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 7);
            args![this, strings].to_vec()
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhkfixedconstraint_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkfixedconstraint_link;
    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const FIXED_COUNT: u32 = 0x0126_8624;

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

    const CONSTRAINT_ATTACH_CINFO: u32 = 0x00c8_9dd0;

    pub(crate) const GENERIC_COUNT: u32 = 0x0126_8f74;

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

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    #[test]
    fn constructor_builds_the_generic_part_then_attaches_the_holder() {
        Diff::new(entry!(0x00cc_7dc0, bhkfixedconstraint_link::constructor_builds_the_generic_part_then_attaches_the_holder(Ptr, u32) -> Ptr)).goes_by_address(&[0x00c8_7c30, 0x00c8_9dd0]).max_calls(2000).float_sweep(24).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e, case|{




        constraint_doubles(e, &[GENERIC_COUNT, FIXED_COUNT]);
        e.register(CONSTRAINT_ATTACH_CINFO, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        let holder = if case.word(0) == 0 { 0x4000u32 } else { 0u32 };
args![this, holder].to_vec()
}).run().assert_same();
    }

    #[test]
    fn factory_builds_a_fixed_constraint_or_nothing() {
        Diff::new(entry!(0x00cc_7e70, bhkfixedconstraint_link::factory_builds_a_fixed_constraint_or_nothing() -> u32)).goes_by_address(&[0x00c8_7c30, 0x00aa_13e0]).max_calls(2000).float_sweep(24).setup(|e,_|{




        constraint_doubles(e, &[GENERIC_COUNT, FIXED_COUNT]);
        allocator_doubles(e);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_fixed_constraint_create_clone() {
        Diff::new(entry!(0x00cc_80d0, bhkfixedconstraint_link::bhk_fixed_constraint_create_clone(Ptr, u32) -> u32)).goes_by_address(&[0x00c8_76f0,0x00c8_7c30,0x00c8_7700, 0x00aa_13e0, 0x00c8_9730]).max_calls(2000).float_sweep(24).setup(|e,_|{




        constraint_doubles(e, &[GENERIC_COUNT, FIXED_COUNT]);
        allocator_doubles(e);
        let this = e.mem.alloc(0x10);
        let tls = e.tls();
        e.mem.set_u32(tls + SCOPE_WORD, 6);
args![this, 0x1234u32].to_vec()
}).run().assert_same();
    }
}
mod bhkforcecontroller_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkforcecontroller_link;
    use engine_typed::havok::HAVOK;
    const FIND_CONTROLLER: u32 = 0x00a5_c570;

    const REMOVE_CONTROLLER: u32 = 0x00a5_c480;

    #[test]
    fn bhk_force_controller_remove_force() {
        Diff::new(entry!(
            0x00cb_9650,
            bhkforcecontroller_link::bhk_force_controller_remove_force(u32)
        ))
        .goes_by_address(&[0x00a5_c570])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(FIND_CONTROLLER, |_, a| Ret {
                eax: if a[0] == 0x4000 { 0x9999 } else { 0 },
                ..Ret::default()
            });
            e.register(REMOVE_CONTROLLER, |_, _| Ret::default());
            e.register(0x0900_000c, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x30),
                ..Ret::default()
            });
            let make_node = |e: &mut Engine, parent: u32| {
                let node = e.mem.alloc(0x40);
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(node, vtable);
                e.mem.set_u32(vtable + 0xc, 0x0900_000c);
                e.mem.set_u32(node + 0x30, parent);
                node
            };
            let child_a = make_node(e, 0);
            let child_b = make_node(e, 0);
            let parent = e.mem.alloc(0x100);
            let children = e.mem.alloc(8);
            e.mem.set_u32(children, child_a);
            e.mem.set_u32(children + 4, child_b);
            e.mem.set_u32(parent + 0xa0, children);
            e.mem.set_u16(parent + 0xa6, 2);
            let root = make_node(e, parent);
            args![root].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkgenericconstraint_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkgenericconstraint_link;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub(crate) const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;

    pub(crate) const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;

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

    pub(crate) const CONSTRAINT_ADOPT_CINFO: u32 = 0x00c8_9c80;

    pub(crate) const CONSTRAINT_CONSTRUCT: u32 = 0x00c8_7c30;

    pub(crate) const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;

    pub(crate) const CONSTRAINT_COUNT: u32 = 0x0126_8188;

    pub(crate) const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;

    pub(crate) const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;

    pub(crate) const GENERIC_COUNT: u32 = 0x0126_8f74;

    pub(crate) const GENERIC_DATA_CONSTRUCT: u32 = 0x00d5_0c90;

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

    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    #[test]
    fn clone_fixed_data() {
        Diff::new(
            entry!(0x00cc_7f30,bhkgenericconstraint_link::clone_fixed_data(Ptr,u32,u32)->u32),
        )
        .goes_by_address(&[0x00d5_0090])
        .setup(|e, _| {
            e.register(0x00d5_0090, |_, _| Ret {
                eax: 0x99,
                ..Ret::default()
            });
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 6);
            args![0x1000u32, 0x3000u32, 0x4000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_data_builds_the_block_once() {
        Diff::new(entry!(0x00d5_0140, bhkgenericconstraint_link::create_data_builds_the_block_once(Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        constraint_doubles(e, &[]);
        allocator_doubles(e);
        e.register(GENERIC_DATA_CONSTRUCT, |_, a| Ret {
            eax: a[0] + 0x10,
            ..Ret::default()
        });
        let holder = e.mem.alloc(0x20);
args![holder].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_generic_constraint_create_clone() {
        Diff::new(entry!(0x00d5_01f0, bhkgenericconstraint_link::bhk_generic_constraint_create_clone(Ptr, u32) -> u32)).goes_by_address(&[0x00c8_76f0,0x00c8_7c30,0x00c8_7700, 0x00aa_13e0, 0x00c8_9730]).max_calls(2000).float_sweep(24).setup(|e,_|{




        constraint_doubles(e, &[GENERIC_COUNT]);
        allocator_doubles(e);
        let this = e.mem.alloc(0x10);
args![this, 0x1234u32].to_vec()
}).run().assert_same();
    }
}
mod bhkdashpotaction_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkdashpotaction_object;
    use engine_typed::havok::HAVOK;
    const BINARY_ACTION_LOAD_BINARY: u32 = 0x00c8_a7a0;

    fn action(e: &mut Engine) -> u32 {
        let this = object(
            e,
            &[
                (0xb4, 0x0900_0100),
                (0xd0, 0x0900_0101),
                (0x8c, 0x0900_0103),
                (0xbc, 0x0900_0104),
            ],
        );
        e.register(0x0900_0100, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0xc),
            ..Ret::default()
        });
        quiet(e, &[0x0900_0101, 0x0900_0103, 0x0900_0104]);
        this
    }

    fn quiet(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register(*addr, |_, _| Ret::default());
        }
    }

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x200);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }

    const HK_DASHPOT_CONSTRUCT: u32 = 0x00d4_d980;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn mark_scope(e: &mut Engine) {
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
    }

    #[test]
    fn bhk_dashpot_action_load_binary() {
        Diff::new(entry!(
            0x00cc_3bd0,
            bhkdashpotaction_object::bhk_dashpot_action_load_binary(Ptr, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            quiet(e, &[BINARY_ACTION_LOAD_BINARY]);
            let this = action(e);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0xc, cinfo);
            for offset in (0..0x40).step_by(4) {
                e.mem.set_u32(cinfo + offset, 0x0102_0300 + offset);
            }
            let stream = e.mem.alloc(0x300);
            e.mem.set_u8(stream + 0x1e5, 1);

            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_dashpot_action_init() {
        Diff::new(entry!(
            0x00cc_3f40,
            bhkdashpotaction_object::bhk_dashpot_action_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            mark_scope(e);

            let allocator = object(e, &[(4, 0x0900_0200)]);
            e.register(0x0900_0200, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router + 0x10, allocator);
            e.map(0x0200_3000, 0x10);
            e.mem.set_u32(0x0200_3000, router);
            e.register(0x00c8_5750, |e, _| Ret {
                eax: e.mem.u32(0x0200_3000),
                ..Ret::default()
            });
            e.register(HK_DASHPOT_CONSTRUCT, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            quiet(e, &[REMOVE_REFERENCE]);
            let this = action(e);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(cinfo + 4, 0xa1);
            e.mem.set_u32(cinfo + 8, 0xb2);
            for i in 0..8u32 {
                e.mem.set_u32(cinfo + 0x10 + 4 * i, 0x100 + i);
            }
            e.mem.set_u32(cinfo + 0x30, 0x7f80_0001);
            e.mem.set_u32(cinfo + 0x34, 0x3f80_0000);

            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkextradata_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkextradata_object;
    use engine_typed::havok::HAVOK;
    const STRINGS_GROW: u32 = 0x0096_ad30;

    const RAW_FREE: u32 = 0x00aa_10f0;

    const BASE_REGISTER_STREAMABLES: u32 = 0x00a7_b290;

    const RAW_ALLOCATE: u32 = 0x00aa_1070;

    fn extra_data(e: &mut Engine, entries: &[u32], capacity: u32) -> u32 {
        let this = e.mem.alloc(0x30);
        let data = e.mem.alloc(4 * capacity.max(1));
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(this + 0x10, data);
        e.mem.set_u32(this + 0x14, capacity);
        e.mem.set_u32(this + 0x18, entries.len() as u32);
        e.mem.set_u32(this + 0x1c, entries.len() as u32);
        e.mem.set_u32(this + 0x20, 1);
        this
    }

    fn object(e: &mut Engine, ref_count: u32) -> u32 {
        let object = ni_object(e, ref_count, 0x0900_0004);
        let vtable = e.mem.u32(object);
        e.mem.set_u32(vtable + 0x54, 0x0900_0054);
        e.mem.set_u32(vtable + 0x60, 0x0900_0060);
        e.mem.set_u32(vtable + 0x48, 0x0900_0048);
        object
    }

    fn object_doubles(e: &mut Engine) {
        interlocked_doubles(e);
        for slot in [0x0900_0004, 0x0900_0054, 0x0900_0060] {
            e.register(slot, |_, _| Ret::default());
        }
        e.register(0x0900_0048, |e, a| Ret {
            eax: a[0] + 0x1000 + e.mem.u32(a[1]),
            ..Ret::default()
        });
        e.register(RAW_FREE, |_, _| Ret::default());
        e.register(RAW_ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
    }

    pub(crate) fn interlocked_doubles(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, ref_count);
        e.mem.set_u32(vtable + 4, delete_slot);
        object
    }

    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    fn array(e: &mut Engine, entries: &[u32], capacity: u32) -> u32 {
        let array = e.mem.alloc(0x30);
        let data = e.mem.alloc(4 * capacity.max(1));
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(array + 4, data);
        e.mem.set_u32(array + 8, capacity);
        e.mem.set_u32(array + 0xc, entries.len() as u32);
        let non_null = entries.iter().filter(|entry| **entry != 0).count();
        e.mem.set_u32(array + 0x10, non_null as u32);
        e.mem.set_u32(array + 0x14, 1);
        array
    }

    const BASE_GET_VIEWER_STRINGS: u32 = 0x00a7_b580;

    const EXTRA_DATA_RTTI: u32 = 0x0126_8598;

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

    pub(crate) const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    pub(crate) const STRINGS_SET_AT: u32 = 0x0096_ae90;

    const ADD_OBJECT: u32 = 0x00cc_2080;

    const ARRAY_SET_SIZE: u32 = 0x00cc_1b40;

    const BASE_COPY_MEMBERS: u32 = 0x00a7_b330;

    #[test]
    fn bhk_extra_data_register_streamables() {
        Diff::new(entry!(0x00cc_1990, bhkextradata_object::bhk_extra_data_register_streamables(Ptr, u32) -> u8))
            .goes_by_address(&[0x00a7_b290])
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                object_doubles(e);
                e.register(BASE_REGISTER_STREAMABLES, |_, _| Ret {
                    eax: 0xff01,
                    ..Ret::default()
                });
                let a = object(e, 1);
                let b = object(e, 1);
                let this = extra_data(e, &[a, 0, b], 4);
                args![this, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn set_size_grows_by_copying_entries_and_adding_references() {
        Diff::new(entry!(
            0x00cc_1b40,
            bhkextradata_object::set_size_grows_by_copying_entries_and_adding_references(Ptr, u32)
        ))
        .goes_by_address(&[0x00aa_1070, 0x00aa_10f0])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            object_doubles(e);
            let a = object(e, 1);
            let b = object(e, 1);
            let this = array(e, &[a, b], 2);
            let _old = e.mem.u32(this + 4);
            args![this, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_all_releases_and_clears_every_entry() {
        Diff::new(entry!(
            0x00cc_1cf0,
            bhkextradata_object::remove_all_releases_and_clears_every_entry(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            object_doubles(e);
            let a = object(e, 1);
            let b = object(e, 2);
            let this = array(e, &[a, 0, b], 4);
            let _data = e.mem.u32(this + 4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_extra_data_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_1f80,
            bhkextradata_object::bhk_extra_data_get_viewer_strings(Ptr, u32)
        ))
        .goes_by_address(&[0x0096_ae90, 0x00a7_b580, 0x00a7_d330])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            object_doubles(e);
            viewer_doubles(e);
            e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.map(EXTRA_DATA_RTTI, 4);
            e.mem.set_u32(EXTRA_DATA_RTTI, 0x300);
            let a = object(e, 1);
            let b = object(e, 1);
            let this = extra_data(e, &[a, 0, b], 4);
            let strings = strings_header(e, 0, 4, 2);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 6);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_into_clone_adds_each_entry_clone_and_restores_the_scope() {
        Diff::new(entry!(
            0x00cc_2120,
            bhkextradata_object::copy_into_clone_adds_each_entry_clone_and_restores_the_scope(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00cc_1b40, 0x00cc_2080, 0x00a7_b330])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            object_doubles(e);
            e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
            e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(ADD_OBJECT, |_, _| Ret::default());
            e.map(0x0900_6000, 4);
            let a = object(e, 1);
            let b = object(e, 1);
            let this = extra_data(e, &[a, 0, b], 3);
            let clone = e.mem.alloc(0x30);
            let context = e.mem.alloc(8);
            e.mem.set_u32(context, 0x20);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 6);
            args![this, clone, context].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkfixedconstraint_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkfixedconstraint_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const FIX: u32 = 0x00cc_7fe0;

    const FIXED_CONSTRUCT: u32 = 0x00cc_7dc0;

    const HOLDER_TEARDOWN: u32 = 0x00c8_9ac0;

    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;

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

    fn fix_doubles(e: &mut Engine, seen: &Seen) {
        let log = Rc::clone(seen);
        e.register_double(FIX, move |e, a| {
            let mut words = vec![a[0], a[1]];
            words.extend((0..5).map(|i| e.mem.u32(a[0] + 4 * i)));
            log.borrow_mut().push(words);
            Ret::default()
        });
        let log = Rc::clone(seen);
        e.register_double(HOLDER_TEARDOWN, move |e, a| {
            log.borrow_mut().push(vec![a[0], a[1], e.mem.u32(a[0])]);
            Ret::default()
        });
        e.register(FIXED_CONSTRUCT, |_, a| Ret {
            eax: a[0] + 0x1000,
            ..Ret::default()
        });
    }

    fn link_with_value(e: &mut Engine, value: u32) -> u32 {
        let link = e.mem.alloc(0x100);
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(link + 0xc, body);
        e.mem.set_u32(body + 8, value);
        link
    }

    fn linked_object(e: &mut Engine, link_d0: u32, link_cc: u32) -> u32 {
        let object = e.mem.alloc(0x20);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(vtable + 0xd0, 0x0900_0d00);
        e.mem.set_u32(vtable + 0xcc, 0x0900_0cc0);
        e.register_double(0x0900_0d00, move |_, _| Ret {
            eax: link_d0,
            ..Ret::default()
        });
        e.register_double(0x0900_0cc0, move |_, _| Ret {
            eax: link_cc,
            ..Ret::default()
        });
        object
    }

    const ROUTER_CELL: u32 = 0x0900_0f00;

    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    #[test]
    fn bhk_fixed_constraint_fix_constraint() {
        Diff::new(entry!(0x00cc_81c0, bhkfixedconstraint_object::bhk_fixed_constraint_fix_constraint(Ptr, f32) -> u32))

            .goes_by_address(&[0x00cc_7fe0, 0x00aa_13e0, 0x00c8_9ac0, 0x00cc_7dc0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                allocator_doubles(e);
                let seen: Seen = Rc::default();
                fix_doubles(e, &seen);
                let first = link_with_value(e, 0x1111);
                let second = link_with_value(e, 0x2222);
                let object = linked_object(e, first, second);
                let tls = e.tls();
                e.mem.set_u32(tls + SCOPE_WORD, 6);
                args![object, 1.0f32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkforcecontroller_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkforcecontroller_object;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const BASE_CONSTRUCT: u32 = 0x00a6_d220;

    const BASE_COPY_MEMBERS: u32 = 0x00a6_cfe0;

    const DEFAULT_VECTOR: u32 = 0x0126_7e30;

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

    #[test]
    fn bhk_force_controller_create_clone() {
        Diff::new(entry!(0x00cb_96c0, bhkforcecontroller_object::bhk_force_controller_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                allocator_doubles(e);
                e.register(BASE_CONSTRUCT, |_, _| Ret::default());
                e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
                e.map(DEFAULT_VECTOR, 0x10);
                let this = e.mem.alloc(0x70);
                for lane in 0..4 {
                    e.mem.set_f32(this + 0x40 + 4 * lane, 1.0 + lane as f32);
                }
                e.mem.set_u32(this + 0x50, 0x7f80_0001);
                args![this, 0x77u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkdashpotaction_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkdashpotaction_sdk;
    use engine_typed::havok::HAVOK;
    const BINARY_ACTION_SAVE_BINARY: u32 = 0x00c8_aac0;

    fn action(e: &mut Engine) -> u32 {
        let this = object(
            e,
            &[
                (0xb4, 0x0900_0100),
                (0xd0, 0x0900_0101),
                (0x8c, 0x0900_0103),
                (0xbc, 0x0900_0104),
            ],
        );
        e.register(0x0900_0100, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0xc),
            ..Ret::default()
        });
        quiet(e, &[0x0900_0101, 0x0900_0103, 0x0900_0104]);
        this
    }

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x200);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }

    fn quiet(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register(*addr, |_, _| Ret::default());
        }
    }

    #[test]
    fn bhk_dashpot_action_save_binary() {
        Diff::new(entry!(
            0x00cc_3c50,
            bhkdashpotaction_sdk::bhk_dashpot_action_save_binary(Ptr, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(BINARY_ACTION_SAVE_BINARY, |e, a| {
                let cinfo = e.mem.u32(a[0] + 0xc);
                let seen = e.mem.u32(cinfo + 0x10);
                e.mem.set_u32(cinfo + 0x3c, seen);
                Ret::default()
            });
            let this = action(e);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0xc, cinfo);
            for offset in (0x10..=0x34).step_by(4) {
                e.mem.set_u32(cinfo + offset, 0x0102_0300 + offset);
            }
            let stream = e.mem.alloc(0x300);
            e.mem.set_u8(stream + 0x1e4, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkgeometryutil_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkgeometryutil_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CREATE_CONVEX_GEOMETRY: u32 = 0x00d5_a630;

    const GEOMETRY_DESTRUCTOR: u32 = 0x00cc_e530;

    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn bhk_geometry_util_compute_planes_from_vertices() {
        Diff::new(entry!(
            0x00d5_a510,
            bhkgeometryutil_sdk::bhk_geometry_util_compute_planes_from_vertices(Ptr, u32, Ptr)
        ))
        .goes_by_address(&[0x00cc_e530, 0x00d5_a630])
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vertices = e.mem.alloc(8);
            e.mem.set_u32(vertices, 0xaaa0);
            e.mem.set_u32(vertices + 4, 7);
            let planes = e.mem.alloc(12);
            for (lane, value) in [0x11u32, 0x22, 0x33].into_iter().enumerate() {
                e.mem.set_u32(planes + 4 * lane as u32, value);
            }
            let seen: Seen = Rc::new(RefCell::new(vec![]));
            let seen_make = seen.clone();
            e.register_double(CREATE_CONVEX_GEOMETRY, move |e, a| {
                let mut row = vec![a[2]];
                for offset in 0..3u32 {
                    row.push(e.mem.u32(a[0] + 4 * offset));
                }

                for offset in 0..6u32 {
                    row.push(e.mem.u32(a[1] + 4 * offset));
                }
                seen_make.borrow_mut().push(row);
                for (lane, value) in [0x101u32, 0x202, 0x303].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            let seen_free = seen.clone();
            e.register_double(GEOMETRY_DESTRUCTOR, move |e, a| {
                let row = (0..3u32).map(|lane| e.mem.u32(a[0] + 4 * lane)).collect();
                seen_free.borrow_mut().push(row);
                Ret::default()
            });
            args![vertices, 0x55u32, planes].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkdashpotaction_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkdashpotaction_service;
    fn action(e: &mut Engine) -> u32 {
        let this = object(
            e,
            &[
                (0xb4, 0x0900_0100),
                (0xd0, 0x0900_0101),
                (0x8c, 0x0900_0103),
                (0xbc, 0x0900_0104),
            ],
        );
        e.register(0x0900_0100, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0xc),
            ..Ret::default()
        });
        quiet(e, &[0x0900_0101, 0x0900_0103, 0x0900_0104]);
        this
    }

    fn mark_scope(e: &mut Engine) {
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
    }

    fn quiet(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register(*addr, |_, _| Ret::default());
        }
    }

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x200);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }

    const BINARY_ACTION_COPY_CINFO: u32 = 0x00c8_a800;

    const DEFAULT_FIRST_FLOAT: u32 = 0x0101_e2bc;

    const DEFAULT_SECOND_FLOAT: u32 = 0x0101_3ea4;

    const POOL_ALLOCATE: u32 = 0x00aa_3e40;

    const BINARY_ACTION_GET_VIEWER_STRINGS: u32 = 0x00c8_ad40;

    const CLASS_TEXT: u32 = 0x0126_85c8;

    const DEFAULT_VECTOR_FLOAT: u32 = 0x0101_1d78;

    const VECTOR_ASSIGN: u32 = 0x004b_4db0;

    const VIEWER_STRING: u32 = 0x00a7_d330;

    #[test]
    fn bhk_dashpot_action_create_cinfo() {
        Diff::new(entry!(0x00cc_3e50, bhkdashpotaction_service::bhk_dashpot_action_create_cinfo(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        mark_scope(e);
        quiet(e, &[BINARY_ACTION_COPY_CINFO]);
        for (addr, bits) in [
            (DEFAULT_FIRST_FLOAT, 0x7f80_0001u32),
            (DEFAULT_SECOND_FLOAT, 0x4000_0000),
        ] {
            e.map(addr, 4);
            e.mem.set_u32(addr, bits);
        }

        e.register(POOL_ALLOCATE, |e, a| {
            let block = e.mem.alloc(a[1]);
            for i in 0..a[1] {
                e.mem.set_u8(block + i, 0xff);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let this = action(e);
        let created = e.mem.alloc(8);
        e.mem.set_u8(created, 9);

args![this, created].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_dashpot_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_4070,
            bhkdashpotaction_service::bhk_dashpot_action_get_viewer_strings(Ptr, u32)
        ))
        .goes_by_address(&[0x00cc_3a50, 0x0096_ae90, 0x00a7_d330, 0x00c8_ad40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            mark_scope(e);
            e.map(0x0126_8000, 0x1000);
            e.set_global(CLASS_TEXT, 0x1111u32);
            for (addr, bits) in [
                (DEFAULT_FIRST_FLOAT, 0x3f80_0000u32),
                (DEFAULT_SECOND_FLOAT, 0x4000_0000),
                (DEFAULT_VECTOR_FLOAT, 0),
            ] {
                e.map(addr, 4);
                e.mem.set_u32(addr, bits);
            }
            quiet(e, &[BINARY_ACTION_GET_VIEWER_STRINGS, 0x0096_ad30]);

            e.register(BINARY_ACTION_COPY_CINFO, |e, a| {
                let local = a[1];
                for offset in [0, 4, 8] {
                    assert_eq!(e.mem.u32(local + offset), 0);
                }
                for offset in (0x10..=0x2c).step_by(4) {
                    assert_eq!(e.mem.u32(local + offset), 0, "offset {offset:x}");
                }
                assert_eq!(e.mem.u32(local + 0x30), 0x3f80_0000);
                assert_eq!(e.mem.u32(local + 0x34), 0x4000_0000);
                Ret::default()
            });
            quiet(e, &[VECTOR_ASSIGN]);
            e.register(VIEWER_STRING, |_, a| Ret {
                eax: a[0] + 1,
                ..Ret::default()
            });
            e.register(0x0096_ae90, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x100 + 4 * a[1], text);
                let count = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, count + 1);
                Ret::default()
            });
            let list = e.mem.alloc(0x200);
            e.mem.set_u16(list + 8, 8);
            let this = e.mem.alloc(0x20);

            args![this, list].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkextendedmeshshape_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraints_and_entities::bhkextendedmeshshape_state;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const COUNT_BASE_A: u32 = 0x0126_80f8;

    const COUNT_BASE_B: u32 = 0x0126_86d0;

    const COUNT_SHAPE: u32 = 0x0126_8678;

    const SLOT_A: u32 = 0x0900_1000;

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

    pub(crate) fn interlocked_doubles(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }

    fn noop(e: &mut Engine, addrs: &[u32]) {
        for &addr in addrs {
            e.register(addr, |_, _| Ret::default());
        }
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        for &(slot, function) in slots {
            e.mem.set_u32(vtable + slot, function);
        }
        object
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

    const ROUTER_CELL: u32 = 0x0900_0f00;

    pub(crate) const CLONE_LOCK: u32 = 0x00c8_76f0;

    pub(crate) const CLONE_UNLOCK: u32 = 0x00c8_7700;

    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    pub(crate) const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    type SlotLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const BASE_CONSTRUCT: u32 = 0x00c8_7c30;

    fn scope_word(e: &mut Engine) -> u32 {
        e.tls() + SCOPE_WORD
    }

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    #[test]
    fn factory_builds_a_shape_or_nothing() {
        Diff::new(entry!(0x00cc_bd70, bhkextendedmeshshape_state::factory_builds_a_shape_or_nothing() -> u32))

            .goes_by_address(&[0x00c8_7c30, 0x00aa_13e0])
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                allocator_doubles(e);
                viewer_doubles(e);
                for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                    e.map(counter, 4);
                }

                noop(e, &[BASE_CONSTRUCT]);
                e.register(HEAP_ALLOCATE, |e, a| {
                    let block = e.mem.alloc(a[0]);
                    for offset in [0xc, 0x10, 0x14] {
                        e.mem.set_u32(block + offset, 0xdead_beef);
                    }
                    Ret {
                        eax: block,
                        ..Ret::default()
                    }
                });
                args![].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_extended_mesh_shape_create_clone() {
        Diff::new(entry!(0x00cc_be10, bhkextendedmeshshape_state::bhk_extended_mesh_shape_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30, 0x00aa_13e0, 0x00c8_76f0, 0x00c8_7700]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                interlocked_doubles(e);
                allocator_doubles(e);
                viewer_doubles(e);
                for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
                    e.map(counter, 4);
                }

                noop(e, &[BASE_CONSTRUCT]);
                let word = scope_word(e);
                e.mem.set_u32(word, 0x33);
                let seen = Rc::new(Cell::new(0u32));
                let log = SlotLog::default();
                let (scope_seen, slot_log) = (seen.clone(), log.clone());
                e.register_double(SLOT_A, move |e, a| {
                    let word = e.tls() + SCOPE_WORD;
                    scope_seen.set(e.mem.u32(word));
                    slot_log.borrow_mut().push((SLOT_A, a.to_vec()));
                    Ret::default()
                });
                let this = object_with_slots(e, &[(0xc4, SLOT_A)]);
                args![this, 0x7000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
