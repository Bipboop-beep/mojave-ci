//! Differential fixtures adapted from the corresponding engine-bs unit tests.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use graph::locks;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

#[path = "bs_test_support/mod.rs"]
mod bs_support;
use bs_support::{copy_fields_input, logged, Log};
mod bsrangenode_cases {
    use super::*;
    use engine_typed::scene::{bsrangenode, SCENE};
    const NI_NODE_COPY_MEMBERS: u32 = 0x00a5_dc80;
    const NI_NODE_LOAD_BINARY: u32 = 0x00a5_dd40;
    const NI_NODE_LINK_OBJECT: u32 = 0x00a5_e9d0;
    const RANGE_CHANGED_CALLBACK: u32 = 0x0120_2e08;
    const NI_ALLOCATE: u32 = 0x00aa_13e0;
    const NI_NODE_REGISTER_STREAMABLES: u32 = 0x00a5_e5b0;
    const NI_NODE_SAVE_BINARY: u32 = 0x00a5_e880;
    const NI_NODE_IS_EQUAL: u32 = 0x00a5_e600;
    const NI_NODE_GET_VIEWER_STRINGS: u32 = 0x00a5_ea70;
    const NI_GET_VIEWER_STRING_BYTE: u32 = 0x00a7_d410;
    const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
    const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
    use bsrangenode::BSRangeNode;
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c457d0_matches() {
            Diff::new(entry!(0x00c4_57d0,bsrangenode::fn_00c457d0(Ptr) -> u32))
                .family(&SCENE)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod tests {
        use super::*;
        fn range_node(e: &mut Engine, low: u8, high: u8, flags: u32) -> Ptr<BSRangeNode> {
            let this = e.new_object::<BSRangeNode>();
            e.set(this, BSRangeNode::cMin, low);
            e.set(this, BSRangeNode::cMax, high);
            e.set(this, BSRangeNode::m_uFlags, flags);
            this
        }

        #[test]
        fn bs_range_node_constructor_matches() {
            Diff::new(entry!(
                0x00c4_50d0,
                bsrangenode::bs_range_node_constructor(Ptr<BSRangeNode>) -> Ptr<BSRangeNode>
            ))
            .family(&SCENE)
            .setup(|e, _| {
                crate::locks::install(e);
                e.map(0x011f_4000, 0x1000);
                e.map(0x0109_b000, 0x1000);
                let this = e.new_object::<BSRangeNode>();
                e.set(this, BSRangeNode::cCurrent, 9);
                args![this].to_vec()
            })
            .goes_by_address(&[0x00a5_c200, 0x00a8_6bf0, 0x004a_ff00])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_set_current_matches() {
            Diff::new(entry!(
                0x00c4_55a0,
                bsrangenode::bs_range_node_set_current(Ptr<BSRangeNode>, u8) -> bool
            ))
            .family(&SCENE)
            .inputs(&[
                engine_core::typed::diff::Input::Of(&[1, 2, 3, 4, 0xff]),
                engine_core::typed::diff::Input::Flag,
                engine_core::typed::diff::Input::Flag,
            ])
            .setup(|e, c| {
                e.map(RANGE_CHANGED_CALLBACK, 4);
                let this = range_node(e, 2, 4, 0x10 | c.word(1));
                if c.word(2) != 0 {
                    e.set_global(RANGE_CHANGED_CALLBACK, 0x00ff_1300u32);
                    e.register(0x00ff_1300, |e, a| {
                        assert_eq!(e.mem.u32(a[0] + 0x30), 0x10 | (1 - a[1]));
                        Ret::default()
                    });
                }
                args![this, c.word(0)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_copy_members_matches() {
            Diff::new(entry!(
                0x00c4_51b0,
                bsrangenode::bs_range_node_copy_members(Ptr<BSRangeNode>, Ptr<BSRangeNode>, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.register(NI_NODE_COPY_MEMBERS, |_, _| Ret::default());
                e.map(RANGE_CHANGED_CALLBACK, 4);
                let this = range_node(e, 1, 3, 0);
                e.set(this, BSRangeNode::cCurrent, 7);
                let destination = range_node(e, 0, 0xff, 0);
                args![this, destination, 0x5555u32].to_vec()
            })
            .goes_by_address(&[0x00a5_dc80])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_load_binary_matches() {
            Diff::new(entry!(
                0x00c4_5220,
                bsrangenode::bs_range_node_load_binary(Ptr<BSRangeNode>, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.register(NI_NODE_LOAD_BINARY, |_, _| Ret::default());
                e.map(RANGE_CHANGED_CALLBACK, 4);
                let stream = e.mem.alloc(0x260);
                let channel = e.mem.alloc(16);
                e.mem.set_u32(stream + 0x24c, channel);
                e.mem.set_u32(channel + 8, 0x0100_0040);
                e.register_double(0x0100_0040, move |e, a| {
                    let at = e.mem.u32(channel + 4);
                    e.mem.set_u8(a[1], [5, 6, 9][at as usize]);
                    1u32.into_ret()
                });
                let this = range_node(e, 0, 0xff, 0);
                args![this, stream].to_vec()
            })
            .goes_by_address(&[0x00a5_dd40])
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c452a0_matches() {
            Diff::new(entry!(
                0x00c4_52a0,
                bsrangenode::fn_00c452a0(Ptr<BSRangeNode>, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                e.register(NI_NODE_LINK_OBJECT, |_, _| Ret::default());
                args![0x5000u32, 0x6000u32].to_vec()
            })
            .goes_by_address(&[0x00a5_e9d0])
            .run()
            .assert_same();
        }
    }
    mod n068_tests {
        use super::*;
        fn node(e: &mut Engine, low: u8, high: u8, current: u8) -> Ptr<BSRangeNode> {
            let this = e.new_object::<BSRangeNode>();
            e.set(this, BSRangeNode::cMin, low);
            e.set(this, BSRangeNode::cMax, high);
            e.set(this, BSRangeNode::cCurrent, current);
            this
        }

        #[test]
        fn bs_range_node_create_clone_matches() {
            Diff::new(entry!(
                0x00c4_5120,
                bsrangenode::bs_range_node_create_clone(Ptr<BSRangeNode>, Ptr) -> Ptr<BSRangeNode>
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                crate::locks::install(e);
                e.map(0x011f_4000, 0x1000);
                e.map(0x0109_b000, 0x1000);
                logged(e, &log, NI_NODE_COPY_MEMBERS, 0);
                e.map(RANGE_CHANGED_CALLBACK, 4);
                let block = e.mem.alloc(0xb0);
                logged(e, &log, NI_ALLOCATE, block);
                let this = node(e, 2, 9, 4);
                args![this, 0x5555u32].to_vec()
            })
            .goes_by_address(&[0x00aa_13e0])
            .goes_by_address(&[0x00a5_c200, 0x00a8_6bf0, 0x004a_ff00, 0x00a5_dc80])
            .run()
            .assert_same();
        }

        #[test]
        fn clone_still_forwards_failed_allocation_to_copy_members() {
            Diff::new(entry!(
                0x00c4_5120,
                bsrangenode::bs_range_node_create_clone(Ptr<BSRangeNode>, Ptr) -> Ptr<BSRangeNode>
            ))
            .setup(|e, _| {
                e.register(NI_ALLOCATE, |_, _| Ret::default());
                e.register(0x00c4_51b0, |_, a| {
                    assert_eq!(&a[1..], &[0, 0x5555]);
                    Ret::default()
                });
                vec![node(e, 2, 9, 4).addr(), 0x5555]
            })
            .goes_by_address(&[NI_ALLOCATE, 0x00c4_51b0])
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c45440_matches() {
            Diff::new(entry!(0x00c4_5440,bsrangenode::fn_00c45440() -> Ptr<BSRangeNode>))
                .family(&SCENE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
                .setup(|e, c| {
                    let log = Log::default();
                    crate::locks::install(e);
                    e.map(0x011f_4000, 0x1000);
                    e.map(0x0109_b000, 0x1000);
                    logged(e, &log, NI_NODE_COPY_MEMBERS, 0);
                    e.map(RANGE_CHANGED_CALLBACK, 4);
                    let block = if c.word(0) == 0 { 0 } else { e.mem.alloc(0xb0) };
                    logged(e, &log, NI_ALLOCATE, block);

                    args![].to_vec()
                })
                .goes_by_address(&[0x00aa_13e0])
                .goes_by_address(&[0x00a5_c200, 0x00a8_6bf0, 0x004a_ff00])
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c452c0_matches() {
            Diff::new(entry!(
                0x00c4_52c0,
                bsrangenode::fn_00c452c0(Ptr<BSRangeNode>, Ptr) -> bool
            ))
            .family(&SCENE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0x200, 0x201])])
            .setup(|e, c| {
                let log = Log::default();
                logged(e, &log, NI_NODE_REGISTER_STREAMABLES, c.word(0));
                args![0x1000u32, 0x2000u32].to_vec()
            })
            .goes_by_address(&[0x00a5_e5b0])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_save_binary_matches() {
            Diff::new(entry!(
                0x00c4_52f0,
                bsrangenode::bs_range_node_save_binary(Ptr<BSRangeNode>, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, NI_NODE_SAVE_BINARY, 0);
                let stream = e.mem.alloc(0x260);
                let channel = e.mem.alloc(16);
                e.mem.set_u32(stream + 0x250, channel);
                e.mem.set_u32(channel + 12, 0x0100_0040);
                let saved = e.mem.alloc(3);
                let this = node(e, 3, 7, 5);
                e.register_double(0x0100_0040, move |e, a| {
                    let at = e.mem.u32(channel + 4);
                    let byte = e.mem.u8(a[1]);
                    assert_eq!(byte, [3, 8, 6][at as usize]);
                    e.mem.set_u8(saved + at, byte);
                    if at == 0 {
                        e.set(this, BSRangeNode::cMax, 8);
                    }
                    if at == 1 {
                        e.set(this, BSRangeNode::cCurrent, 6);
                    }
                    1u32.into_ret()
                });

                args![this, stream].to_vec()
            })
            .goes_by_address(&[0x00a5_e880])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_is_equal_matches() {
            Diff::new(entry!(
                0x00c4_5380,
                bsrangenode::bs_range_node_is_equal(Ptr<BSRangeNode>, Ptr<BSRangeNode>) -> bool
            ))
            .family(&SCENE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let log = Log::default();
                logged(e, &log, NI_NODE_IS_EQUAL, u32::from(c.word(0) != 0));
                let this = node(e, 1, 2, 3);
                let same = match c.word(0) {
                    2 => node(e, 2, 2, 3),
                    3 => node(e, 1, 3, 3),
                    4 => node(e, 1, 2, 4),
                    _ => node(e, 1, 2, 3),
                };
                args![this, same].to_vec()
            })
            .goes_by_address(&[0x00a5_e600])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_range_node_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c4_54c0,
                bsrangenode::bs_range_node_get_viewer_strings(Ptr<BSRangeNode>, Ptr)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, NI_NODE_GET_VIEWER_STRINGS, 0);
                e.register(NI_GET_VIEWER_STRING_BYTE, |_, a| (a[0] + a[1]).into_ret());
                e.register(NI_GET_VIEWER_STRING_BOOL, |_, a| (a[0] + a[1]).into_ret());
                let l = log.clone();
                e.register_double(VIEWER_STRINGS_ADD, move |e, a| {
                    l.borrow_mut().push((0, vec![a[0], e.mem.u32(a[1])]));
                    Ret::default()
                });
                let this = node(e, 1, 2, 3);
                e.set(this, BSRangeNode::bEnabled, 7);
                args![this, 0x6000u32].to_vec()
            })
            .goes_by_address(&[0x00a5_ea70, 0x00a7_d410, 0x0096_a610, 0x00a7_d370])
            .run()
            .assert_same();
        }
    }
}
mod bsreference_cases {
    use super::*;
    use engine_typed::scene::{bsreference, SCENE};
    const REGISTER_STREAMABLES_TARGET_00A5D2F0: u32 = 0x00a5_d2f0;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
    const NI_ALLOCATE: u32 = 0x00aa_13e0;
    const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
    const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
    const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
    const OBJECT_BASE_STREAM_CALL: u32 = 0x00a8_9af0;
    const NI_STREAM_LOAD_C_STRING: u32 = 0x00a6_4ce0;
    const NI_STREAM_SAVE_C_STRING: u32 = 0x00a6_4160;
    const NI_STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
    const NI_STREAM_GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
    const STREAM_SAVE_WORD: u32 = 0x0044_adf0;
    const REFERENCE_MAP_LOOKUP: u32 = 0x0085_3130;
    const NAME: u32 = 0x8;
    const NI_T_ARRAY_CONSTRUCT: u32 = 0x0068_ac40;
    const NODE_ARRAY_SET_SIZE: u32 = 0x00c4_c920;
    mod tests {
        use super::*;

        #[test]
        fn bs_node_references_register_streamables_matches() {
            Diff::new(
                entry!(0x00c6_4b70,bsreference::bs_node_references_register_streamables(Ptr, Ptr) -> u8),
            )
            .family(&SCENE)
            .setup(|e, _| {
                // The double sets bit 8 too: only the low byte (AL) is the result.
                e.register(REGISTER_STREAMABLES_TARGET_00A5D2F0, |_, a| {
                    (0x100 | (a[1] & 1)).into_ret()
                });
                let argument = 0x2001u32;
                args![0x1000u32, argument].to_vec()
            })
            .goes_by_address(&[0x00a5_d2f0])
            .run()
            .assert_same();
        }
    }
    mod n068_tests {
        use super::*;

        #[test]
        fn bs_reference_set_name_matches() {
            Diff::new(entry!(
                0x00c6_4780,
                bsreference::bs_reference_set_name(Ptr, u32)
            ))
            .family(&SCENE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let log = Log::default();
                logged(e, &log, MEMORY_MANAGER_DEALLOCATE, 0);
                let block = if c.word(0) == 1 { 0 } else { e.mem.alloc(0x10) };
                logged(e, &log, MEMORY_MANAGER_ALLOCATE, block);
                let this = e.mem.alloc(0xc);
                e.mem.set_u32(this + NAME, 0x7777);
                let name = e.mem.alloc(8);
                e.mem.set_cstr(name, b"Bip01");
                args![this, if c.word(0) == 0 { 0 } else { name }].to_vec()
            })
            .goes_by_address(&[0x00ec_6130, 0x00ec_65a6])
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c64810_matches() {
            Diff::new(entry!(0x00c6_4810,bsreference::fn_00c64810() -> u32))
                .family(&SCENE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
                .setup(|e, c| {
                    let log = Log::default();
                    logged(e, &log, NI_OBJECT_CONSTRUCT, 0);
                    logged(e, &log, NI_T_ARRAY_CONSTRUCT, 0);
                    let block = if c.word(0) == 1 { e.mem.alloc(0x18) } else { 0 };
                    logged(e, &log, NI_ALLOCATE, block);
                    args![].to_vec()
                })
                .goes_by_address(&[0x00aa_13e0, NI_OBJECT_CONSTRUCT])
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c649f0_matches() {
            Diff::new(entry!(0x00c6_49f0,bsreference::fn_00c649f0() -> u32))
                .family(&SCENE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
                .setup(|e, c| {
                    let log = Log::default();
                    logged(e, &log, NI_OBJECT_CONSTRUCT, 0);
                    logged(e, &log, NI_T_ARRAY_CONSTRUCT, 0);
                    let block = if c.word(0) == 1 { e.mem.alloc(0x18) } else { 0 };
                    logged(e, &log, NI_ALLOCATE, block);

                    args![].to_vec()
                })
                .goes_by_address(&[0x00aa_13e0, NI_OBJECT_CONSTRUCT, NI_T_ARRAY_CONSTRUCT])
                .run()
                .assert_same();
        }

        #[test]
        fn bs_reference_load_binary_matches() {
            Diff::new(entry!(
                0x00c6_48a0,
                bsreference::bs_reference_load_binary(Ptr, u32)
            ))
            .family(&SCENE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                let log = Log::default();
                logged(e, &log, NI_OBJECT_LOAD_BINARY, 0);
                let mode = c.word(0);
                e.register_double(NI_STREAM_LOAD_C_STRING, move |e, a| {
                    e.mem.set_u32(a[1], if mode == 1 { 0 } else { 0x4242 });
                    Ret::default()
                });
                e.register_double(REFERENCE_MAP_LOOKUP, move |e, a| {
                    assert_eq!(&a[..2], &[0x5050, 0x4242]);
                    assert_eq!(e.mem.u32(a[2]), 0);
                    if mode == 3 {
                        e.mem.set_u32(a[2], 0x5151);
                    }
                    (mode == 3).into_ret()
                });
                let vtable = e.mem.alloc(0x30);
                e.mem.set_u32(vtable + 0x28, 0x0040_6200);
                logged(e, &log, 0x0040_6200, 0);
                let stream = e.mem.alloc(0x600);
                e.mem.set_u32(stream, vtable);
                if mode != 0 {
                    e.mem.set_u32(stream + 0x5c4, 0x5050);
                }
                let this = e.mem.alloc(0xc);
                args![this, stream].to_vec()
            })
            .goes_by_address(&[0x00a5_d610, REFERENCE_MAP_LOOKUP])
            .goes_by_address(&[NI_STREAM_LOAD_C_STRING])
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c64930_matches() {
            Diff::new(entry!(0x00c6_4930, bsreference::fn_00c64930(Ptr, u32)))
                .family(&SCENE)
                .setup(|_e, _| args![0x1000u32, 0x2000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c64940_matches() {
            Diff::new(entry!(0x00c6_4940,bsreference::fn_00c64940(Ptr, u32) -> bool))
                .family(&SCENE)
                .setup(|e, _| {
                    e.call(0x00c6_4930, &args![0x1000u32, 0x2000u32]);
                    args![0x1000u32, 0x2000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_reference_save_binary_matches() {
            Diff::new(entry!(
                0x00c6_4950,
                bsreference::bs_reference_save_binary(Ptr, u32)
            ))
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, OBJECT_BASE_STREAM_CALL, 0);
                logged(e, &log, NI_STREAM_SAVE_C_STRING, 0);
                let this = e.mem.alloc(0xc);
                e.mem.set_u32(this + NAME, 0x3333);
                args![this, 0x6000u32].to_vec()
            })
            .goes_by_address(&[0x00a8_9af0])
            .goes_by_address(&[NI_STREAM_SAVE_C_STRING])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_reference_is_equal_matches() {
            Diff::new(entry!(0x00c6_4980,bsreference::bs_reference_is_equal(Ptr, u32) -> bool))
                .family(&SCENE)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5])])
                .setup(|e, c| {
                    let log = Log::default();
                    logged(e, &log, NI_OBJECT_IS_EQUAL, u32::from(c.word(0) != 5));
                    let this = e.mem.alloc(0xc);
                    let other = e.mem.alloc(0xc);
                    let a = e.mem.alloc(8);
                    e.mem.set_cstr(a, b"Name");
                    let b = e.mem.alloc(8);
                    e.mem.set_cstr(b, b"nAME");
                    if c.word(0) > 0 {
                        e.mem.set_u32(this + 8, a);
                    }
                    if c.word(0) > 1 {
                        e.mem.set_u32(other + 8, if c.word(0) == 2 { a } else { b });
                    }
                    if c.word(0) == 4 {
                        e.mem.set_cstr(b, b"Other");
                    }
                    args![this, other].to_vec()
                })
                .goes_by_address(&[0x00a5_d470])
                .goes_by_address(&[0x00ec_68e4])
                .run()
                .assert_same();
        }

        #[test]
        fn bs_node_references_load_binary_matches() {
            Diff::new(entry!(
                0x00c6_4aa0,
                bsreference::bs_node_references_load_binary(Ptr, u32)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                let log = Log::default();
                logged(e, &log, NI_OBJECT_LOAD_BINARY, 0);
                logged(e, &log, NI_STREAM_READ_MULTIPLE_LINK_IDS, 0);
                args![0x1000u32, 0x6000u32].to_vec()
            })
            .goes_by_address(&[0x00a5_d610])
            .goes_by_address(&[NI_STREAM_READ_MULTIPLE_LINK_IDS])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_node_references_link_object_matches() {
            Diff::new(entry!(
                0x00c6_4ad0,
                bsreference::bs_node_references_link_object(Ptr, u32)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 6, 7])])
            .setup(|e, c| {
                let log = Log::default();
                logged(e, &log, OBJECT_BASE_STREAM_CALL, 0);
                logged(e, &log, NODE_ARRAY_SET_SIZE, 0);
                logged(e, &log, NI_STREAM_GET_NUMBER_OF_LINK_IDS, c.word(0));
                let parent = e.mem.alloc(4);
                let vt = e.mem.alloc(0xe0);
                e.mem.set_u32(parent, vt);
                e.mem.set_u32(vt + 0xdc, 0x0050_0120);
                let mut objects = [0, 0x1400, parent, 0, parent, 0x3200].into_iter();
                e.register_double(0x00a6_3430, move |_, _| objects.next().unwrap().into_ret());
                e.register_double(0x0050_0120, move |_, a| {
                    assert_eq!(a, [parent, 0x3200, 0]);
                    Ret::default()
                });
                args![0x1000u32, 0x6000u32].to_vec()
            })
            .goes_by_address(&[0x00a8_9af0, NODE_ARRAY_SET_SIZE])
            .goes_by_address(&[NI_STREAM_GET_NUMBER_OF_LINK_IDS, 0x00a6_3430])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_node_references_save_binary_matches() {
            Diff::new(entry!(
                0x00c6_4b90,
                bsreference::bs_node_references_save_binary(Ptr, u32)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 3])])
            .setup(|e, c| {
                let log = Log::default();
                logged(e, &log, OBJECT_BASE_STREAM_CALL, 0);
                e.register(STREAM_SAVE_WORD, |_, _| Ret::default());
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0x30, 0x0040_6400);

                let stream = e.mem.alloc(4);
                e.mem.set_u32(stream, vtable);
                let first = e.mem.alloc(0x20);
                e.mem.set_u32(first + 0x18, 0x1111);
                let third = e.mem.alloc(0x20);
                e.mem.set_u32(third + 0x18, 0x3333);
                let base = e.mem.alloc(0x10);
                e.mem.set_u32(base, first);
                e.mem.set_u32(base + 8, first);
                e.mem.set_u32(base + 0xc, 0x9999);
                let this = e.mem.alloc(0x18);
                e.mem.set_u32(this + 0xc, base);
                e.mem.set_u16(this + 0x14, c.word(0) as u16);
                let replacement = e.mem.alloc(12);
                e.mem.set_u32(replacement + 8, third);
                let mut index = 0usize;
                e.register_double(0x0040_6400, move |e, a| {
                    assert_eq!(a[1], [0x1111, first, 0x3333, third][index]);
                    if index == 0 {
                        e.mem.set_u32(this + 0xc, replacement);
                        e.mem.set_u16(this + 0x14, 0);
                    }
                    index += 1;
                    Ret::default()
                });
                args![this, stream].to_vec()
            })
            .goes_by_address(&[0x00a8_9af0, 0x0044_adf0])
            .run()
            .assert_same();
        }
    }
}
#[path = "bs_test_support/graph.rs"]
mod graph;
mod bsscenegraph_cases {
    use super::*;
    use crate::graph::{setup_engine, OBJECT_VTABLE};
    use engine_typed::scene::bsscenegraph;
    type Graph = Ptr<BSSceneGraph>;
    use bsscenegraph::BSSceneGraph;
    mod tests {
        use super::*;
        #[test]
        fn bs_scene_graph_bs_scene_graph_matches() {
            const DISTANCES: &[u32] = &[10.0f32.to_bits(), 7.312_51f32.to_bits()];
            Diff::new(entry!(
                0x00c5_17b0,
                bsscenegraph::bs_scene_graph_bs_scene_graph(
                    Ptr<BSSceneGraph>,
                    u32,
                    bool,
                    Ptr,
                ) -> Ptr<BSSceneGraph>
            ))
            .control_words(crate::ROUNDING_BY_THREAD)
            .inputs(&[
                engine_core::typed::diff::Input::Of(DISTANCES),
                engine_core::typed::diff::Input::Flag,
                engine_core::typed::diff::Input::Of(&[0, 1, 2]),
            ])
            .setup(|e, c| {
                setup_engine(e);
                e.mem.set_u32(0x0120_3148, c.word(0));
                let graph: Graph = e.new_object();

                let mut first_slot = None;
                let mut names = 0;
                e.register_double(0x00a5_b950, move |_, a| {
                    let first = *first_slot.get_or_insert(a[1]);
                    assert_eq!(a[1], first - 12 * names);
                    names += 1;
                    Ret::default()
                });
                let camera = match c.word(2) {
                    1 => {
                        let camera = e.mem.alloc(0x114);
                        e.mem.set_u32(camera, OBJECT_VTABLE);
                        camera
                    }
                    2 => {
                        e.register(0x00aa_3e40, |e, a| {
                            if a[1] == 200 {
                                Ret::default()
                            } else {
                                e.mem.alloc(a[1]).into_ret()
                            }
                        });
                        0
                    }
                    _ => 0,
                };
                args![graph, 0x4444u32, c.word(1) != 0, camera].to_vec()
            })
            .goes_by_address(&[
                0x00a5_ecb0,
                0x004a_0eb0,
                0x0040_6d00,
                0x00a5_b950,
                0x00aa_13e0,
                0x0043_81d0,
                0x00a5_ed10,
                0x00a7_12f0,
                0x0066_b0d0,
                0x00c5_2450,
                0x00c5_2020,
                0x00c5_1f20,
                0x0054_6780,
            ])
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c51df0_matches() {
            Diff::new(entry!(
                0x00c5_1df0,
                bsscenegraph::fn_00c51df0(Ptr<BSSceneGraph>)
            ))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                setup_engine(e);
                let graph: Graph = e.new_object();
                let culler = e.mem.alloc(8);
                e.mem.set_u32(culler, OBJECT_VTABLE);
                e.set(graph, BSSceneGraph::pCuller, Ptr::new(culler));
                let visible = e.mem.alloc(8);
                e.mem.set_u32(visible, 0x9876);
                e.set(graph, BSSceneGraph::pVisArray, Ptr::new(visible));
                let camera = e.mem.alloc(8);
                e.mem.set_u32(camera, OBJECT_VTABLE);
                if c.word(0) != 0 {
                    // Leave a camera in the holder for the final release.
                    e.register(0x0066_b0d0, |_, _| Ret::default());
                }
                e.mem
                    .set_u32(camera + 4, if c.word(0) == 1 { 1 } else { 2 });
                e.set(graph, BSSceneGraph::spCamera, Ptr::new(camera));

                args![graph].to_vec()
            })
            .goes_by_address(&[0x0066_b0d0, 0x00aa_10f0, 0x00a5_e930])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scene_graph_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00c5_2830,
                bsscenegraph::bs_scene_graph_scalar_deleting_destructor(
                    Ptr<BSSceneGraph>,
                    u32,
                )
                    -> Ptr<BSSceneGraph>
            ))
            .goes_by_address(&[0x00c5_1df0, 0x00aa_1460])
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, c| {
                setup_engine(e);
                let graph: Graph = e.new_object();

                args![graph, c.word(0)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scene_graph_get_rtti_matches() {
            Diff::new(entry!(
                0x00c5_2870,
                bsscenegraph::bs_scene_graph_get_rtti(Ptr<BSSceneGraph>) -> u32
            ))
            .setup(|e, _| {
                setup_engine(e);
                args![0u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsscissortrishape_cases {
    use super::*;
    use engine_typed::scene::{bsscissortrishape, SCENE};
    const ALLOCATE: u32 = 0x00aa_13e0;
    const FREE_SIZED: u32 = 0x00aa_1460;
    const NI_TRI_SHAPE_CONSTRUCT_DEFAULT: u32 = 0x00a7_44a0;
    const NI_TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;
    const NI_TRI_SHAPE_DESTRUCT: u32 = 0x00a8_9760;
    const NI_TRI_SHAPE_COPY_MEMBERS: u32 = 0x00a7_44c0;
    const NI_TRI_SHAPE_GET_VIEWER_STRINGS: u32 = 0x00a7_4690;
    const NI_TRI_SHAPE_RENDER_IMMEDIATE: u32 = 0x00a7_45c0;
    type Shape = Ptr<BSScissorTriShape>;
    use bsscissortrishape::BSScissorTriShape;
    mod tests {
        use super::*;
        fn setup_engine(e: &mut Engine) {
            for addr in [
                NI_TRI_SHAPE_CONSTRUCT_DEFAULT,
                NI_TRI_SHAPE_CONSTRUCT,
                NI_TRI_SHAPE_DESTRUCT,
                NI_TRI_SHAPE_COPY_MEMBERS,
                NI_TRI_SHAPE_GET_VIEWER_STRINGS,
                NI_TRI_SHAPE_RENDER_IMMEDIATE,
                FREE_SIZED,
                DEVICE_SET_STATE,
                DEVICE_SET_RECTANGLE,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
        }
        fn set_rect(e: &mut Engine, shape: Shape, rect: [i32; 4]) {
            e.set(shape, BSScissorTriShape::kRect_left, rect[0]);
            e.set(shape, BSScissorTriShape::kRect_top, rect[1]);
            e.set(shape, BSScissorTriShape::kRect_right, rect[2]);
            e.set(shape, BSScissorTriShape::kRect_bottom, rect[3]);
        }
        const DEVICE_SET_STATE: u32 = 0x7100_1000;
        const DEVICE_SET_RECTANGLE: u32 = 0x7100_2000;

        #[test]
        fn fn_00c5ceb0_matches() {
            Diff::new(entry!(
                0x00c5_ceb0,
                bsscissortrishape::fn_00c5ceb0(Ptr<BSScissorTriShape>) -> Ptr<BSScissorTriShape>
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();

                args![shape].to_vec()
            })
            .goes_by_address(&[0x00a7_44a0])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scissor_tri_shape_bs_scissor_tri_shape_matches() {
            Diff::new(entry!(
                0x00c5_cf30,
                bsscissortrishape::bs_scissor_tri_shape_bs_scissor_tri_shape(
                    Ptr<BSScissorTriShape>,
                    u16,
                    u32,
                    u32,
                    u32,
                    u32,
                    u16,
                    u32,
                    u16,
                    u32,
                    i32,
                    i32,
                    i32,
                    i32,
                )
                    -> Ptr<
                    BSScissorTriShape,
                >
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();

                args![
                    shape,
                    0xffff_0003u32,
                    2u32,
                    3u32,
                    4u32,
                    5u32,
                    0x1_0006u32,
                    7u32,
                    0x2_0008u32,
                    9u32,
                    -1i32,
                    2i32,
                    30i32,
                    40i32
                ]
                .to_vec()
            })
            .goes_by_address(&[0x00a7_4410])
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5cfb0_matches() {
            Diff::new(entry!(
                0x00c5_cfb0,
                bsscissortrishape::fn_00c5cfb0(Ptr<BSScissorTriShape>)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();

                args![shape].to_vec()
            })
            .goes_by_address(&[0x00a8_9760])
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5cfd0_matches() {
            Diff::new(entry!(
                0x00c5_cfd0,
                bsscissortrishape::fn_00c5cfd0(Ptr<BSScissorTriShape>, i32, i32, i32, i32)
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();
                args![shape, 1i32, 2i32, 3i32, 4i32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn failed_scissor_clone_forwards_null_to_copy_members() {
            Diff::new(entry!(
                0x00c5_d010,
                bsscissortrishape::bs_scissor_tri_shape_create_clone(
                    Ptr<BSScissorTriShape>,
                    u32,
                )
                    -> Ptr<BSScissorTriShape>
            ))
            .setup(|e, _| {
                e.register(ALLOCATE, |_, _| Ret::default());
                e.register(0x00c5_d0a0, |_, a| {
                    assert_eq!(&a[1..], &[0, 0x44]);
                    Ret::default()
                });
                vec![e.new_object::<BSScissorTriShape>().addr(), 0x44]
            })
            .goes_by_address(&[ALLOCATE, 0x00c5_d0a0])
            .run()
            .assert_same();
        }
        #[test]
        fn bs_scissor_tri_shape_create_clone_matches() {
            Diff::new(entry!(
                0x00c5_d010,
                bsscissortrishape::bs_scissor_tri_shape_create_clone(
                    Ptr<BSScissorTriShape>,
                    u32,
                )
                    -> Ptr<BSScissorTriShape>
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                let shape: Shape = e.new_object();
                set_rect(e, shape, [5, 6, 7, 8]);

                args![shape, 0x44u32].to_vec()
            })
            .goes_by_address(&[0x00aa_13e0, 0x00a7_44a0, 0x00a7_44c0])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scissor_tri_shape_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c5_d0f0,
                bsscissortrishape::bs_scissor_tri_shape_get_viewer_strings(
                    Ptr<BSScissorTriShape>,
                    Ptr,
                )
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);

                args![0x10u32, 0x20u32].to_vec()
            })
            .goes_by_address(&[0x00a7_4690])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scissor_tri_shape_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00c5_d260,
                bsscissortrishape::bs_scissor_tri_shape_scalar_deleting_destructor(
                    Ptr<BSScissorTriShape>,
                    u32,
                )
                    -> Ptr<
                    BSScissorTriShape,
                >
            ))
            .family(&SCENE)
            .inputs(&[engine_core::typed::diff::Input::Of(&[2, 3])])
            .setup(|e, c| {
                setup_engine(e);
                let shape: Shape = e.new_object();

                args![shape, c.word(0)].to_vec()
            })
            .goes_by_address(&[0x00a8_9760, FREE_SIZED])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_scissor_tri_shape_get_rtti_matches() {
            Diff::new(entry!(
                0x00c5_d2a0,
                bsscissortrishape::bs_scissor_tri_shape_get_rtti(Ptr<BSScissorTriShape>) -> u32
            ))
            .family(&SCENE)
            .setup(|e, _| {
                setup_engine(e);
                args![0u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod edges {
    use super::*;
    use engine_core::typed::diff::Input;
    use engine_typed::scene::{bsrangenode as range, bsscissortrishape as shape, SCENE};
    use range::BSRangeNode;
    use shape::BSScissorTriShape;
    #[test]
    fn copy_fields() {
        Diff::new(entry!(
            0x00c5_d0a0,
            shape::fn_00c5d0a0(Ptr<BSScissorTriShape>, Ptr<BSScissorTriShape>, u32)
        ))
        .family(&SCENE)
        .setup(|e, _| {
            e.register(0x00a7_44c0, |_, _| Ret::default());
            copy_fields_input(e)
        })
        .goes_by_address(&[0x00a7_44c0])
        .run()
        .assert_same();
    }
    #[test]
    fn clipping_state_restored() {
        Diff::new(entry!(
            0x00c5_d110,
            shape::bs_scissor_tri_shape_render_immediate(Ptr<BSScissorTriShape>, Ptr)
        ))
        .family(&SCENE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, c| {
            let s = e.mem.alloc(0xd4);
            let r = e.mem.alloc(0x290);
            let dev = e.mem.alloc(4);
            let table = e.mem.alloc(0x130);
            let (rect, enabled) = [
                ([0i32, 0, 0, 0], false),
                ([0, 0, 1, 0], false),
                ([-3, 0, -1, 0], true),
                ([2, 0, 3, 0], true),
                ([0, -4, 0, -1], true),
                ([0, 2, 0, 8], true),
                ([-2, -1, 3, 4], false),
                ([2, 2, 1, 1], false),
                ([0, -1, 0, 0], false),
                ([0, 0, 0, 2], false),
            ][c.word(0) as usize];
            for (i, word) in rect.into_iter().enumerate() {
                e.mem.set_u32(s + 0xc4 + 4 * i as u32, word as u32);
            }
            let second = e.mem.alloc(4);
            let final_device = e.mem.alloc(4);
            e.mem.set_u32(second, table);
            e.mem.set_u32(final_device, table);
            e.mem.set_u32(r + 0x288, dev);
            e.mem.set_u32(dev, table);
            e.mem.set_u32(table + 0xe4, 0x00ff_3000);
            e.mem.set_u32(table + 0x12c, 0x00ff_3010);
            e.register_double(0x00ff_3000, move |e, a| {
                assert!(enabled);
                if a[2] == 1 {
                    assert_eq!(a, [dev, 0xae, 1]);
                    e.mem.set_u32(r + 0x288, second);
                } else {
                    assert_eq!(a, [final_device, 0xae, 0]);
                }
                Ret::default()
            });
            e.register_double(0x00ff_3010, move |_, a| {
                assert_eq!(a, [second, s + 0xc4]);
                Ret::default()
            });
            e.register_double(0x00a7_45c0, move |e, a| {
                assert_eq!(a, [s, r]);
                assert_eq!(e.mem.u32(r + 0x288), if enabled { second } else { dev });
                e.mem.set_u32(r + 0x288, final_device);
                Ret::default()
            });
            vec![s, r]
        })
        .goes_by_address(&[0x00a7_45c0])
        .run()
        .assert_same();
    }
    #[test]
    fn name_ranges() {
        Diff::new(entry!(
            0x00c4_5670,
            range::bs_range_node_parse_name_for_ranges(Ptr<BSRangeNode>)
        ))
        .family(&SCENE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, c| {
            let s = e.mem.alloc(0xb0);
            let name = e.mem.alloc(32) + 1;
            let names: &[&[u8]] = &[
                b"Range3-7",
                b"Range7-3",
                b"Range-4",
                b"Range5-",
                b"Range6",
                b"Range",
                b"",
                b"42",
                b"Range-",
                b"Range8-511",
            ];
            e.mem.set_cstr(name, names[c.word(0) as usize]);
            e.mem.set_u32(s + 8, name);
            e.map(0x0103_45e0, 2);
            e.mem.set_cstr(0x0103_45e0, b"-");
            e.register(0x00ec_7750, |e, a| {
                e.mem
                    .cstr(a[0])
                    .iter()
                    .position(|x| *x == b'-')
                    .map_or(0, |i| a[0] + i as u32)
                    .into_ret()
            });
            e.register(0x00ec_a6d3, |e, a| {
                e.mem
                    .cstr(a[0])
                    .iter()
                    .take_while(|x| x.is_ascii_digit())
                    .fold(0u32, |n, x| n * 10 + u32::from(x - b'0'))
                    .into_ret()
            });
            vec![s]
        })
        .goes_by_address(&[0x00ec_6130, 0x00ec_7750, 0x00ec_a6d3])
        .run()
        .assert_same();
    }
}
