use super::*;
use env::cast;

#[test]
fn controller_state() {
    Diff::new(entry!(0x0063_2d00,cast::controller_state(Ptr)->u32))
        .inputs(&[Input::Of(&[0, 1, 0x8000_0001, u32::MAX])])
        .setup(|e, c| {
            let controller = e.mem.alloc(0x604);
            e.mem.set_u32(controller + 0x600, c.word(0));
            vec![controller]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_hit_vectors() {
    Diff::new(entry!(0x0063_2dc0,cast::copy_hit_vectors(Ptr,Ptr)->Ptr))
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 4, 16, 32]), Input::Flag])
        .setup(|e, c| {
            let base = e.mem.alloc(64);
            for offset in (0..64).step_by(4) {
                e.mem.set_u32(base + offset, 0x7f80_0001 + offset);
            }
            let other = base + c.word(0);
            if c.word(1) == 0 {
                vec![base, other]
            } else {
                vec![other, base]
            }
        })
        .run()
        .assert_same();
}

#[test]
fn set_cast_layers() {
    Diff::new(entry!(0x0063_2df0,cast::set_cast_layers(Ptr)->u32))
        .goes_by_address(&[0x00c8_2870])
        .inputs(&[Input::Of(&[0, 1, 0x8000_0001])])
        .setup(|e, c| {
            let eax = c.word(0);
            e.register_double(0x00c8_2870, move |_, a| {
                assert_eq!(a, [0x28, 0x700e_ef7e, 0]);
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn cast_ray() {
    Diff::new(entry!(0x0063_2c30,cast::cast_ray(Ptr,Ptr,Ptr,Ptr)->Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let caster = e.mem.alloc(4);
            let table = e.mem.alloc(36);
            let flag = e.mem.alloc(4);
            let input = e.mem.alloc(0x28);
            let output = e.mem.alloc(0x4c);
            let hit = c.word(0);
            e.mem.set_u32(caster, table);
            e.mem.set_u32(table + 32, 0x0f01_4010);
            e.register_double(0x0f01_4010, move |e, a| {
                assert_eq!(a, [caster, flag, input, output]);
                e.mem.set_u8(flag, hit as u8);
                e.mem
                    .set_f32(output + 16, if hit == 0 { 1.0 } else { 0.25 });
                Ret {
                    eax: output,
                    ..Ret::default()
                }
            });
            vec![caster, flag, input, output]
        })
        .run()
        .assert_same();
}

#[test]
fn ray_hit() {
    Diff::new(entry!(0x0063_2c60,cast::ray_hit(Ptr,Ptr)->Ptr))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[
            Input::Of(&[
                0x3f7f_ffff,
                0x3f80_0000,
                0x3f80_0001,
                0x8000_0000,
                0x7f80_0001,
                0xffc0_0001,
            ]),
            Input::Flag,
        ])
        .setup(|e, c| {
            e.map(0x0101_2000, 4096);
            e.mem.set_f64(0x0101_2070, 1.0);
            let output = e.mem.alloc(0x4c);
            e.mem.set_u32(output + 16, c.word(0));
            let flag = if c.word(1) == 0 {
                output + 16
            } else {
                e.mem.alloc(4)
            };
            vec![output, flag]
        })
        .run()
        .assert_same();
}

#[test]
fn initialize_ray() {
    Diff::new(entry!(0x0063_2ca0,cast::initialize_ray(Ptr)->Ptr))
        .family(&engine_core::typed::leaf::LEAVES)
        .setup(|e, _| {
            let ray = e.mem.alloc(0x28);
            for offset in (0..0x28).step_by(4) {
                e.mem.set_u32(ray + offset, 0x7f80_0001 + offset);
            }
            vec![ray]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_contact() {
    Diff::new(entry!(0x0063_2d40,cast::copy_contact(Ptr,Ptr)->Ptr))
        .family(&env::ENV)
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 4, 16, 32, 0x70]), Input::Flag])
        .setup(|e, c| {
            let base = e.mem.alloc(0xe0);
            for offset in (0..0xe0).step_by(4) {
                e.mem.set_u32(base + offset, 0x7f80_0001 + offset);
            }
            let other = base + c.word(0);
            if c.word(1) == 0 {
                vec![base, other]
            } else {
                vec![other, base]
            }
        })
        .run()
        .assert_same();
}

#[test]
fn pick_result() {
    Diff::new(entry!(0x0063_2ce0,cast::pick_result(Ptr)->u8))
        .inputs(&[Input::Of(&[0, 1, 2, 0xff])])
        .setup(|e, c| {
            let pick = e.mem.alloc(0xb0);
            e.mem.set_u32(pick + 0xac, 0xdead_be00 | c.word(0));
            vec![pick]
        })
        .run()
        .assert_same();
}
#[test]
fn set_pick_mode() {
    Diff::new(entry!(0x0063_2d20, cast::set_pick_mode(Ptr, u8)))
        .inputs(&[Input::Of(&[0, 1, 2, 0xff, 0xffff_ff80])])
        .setup(|e, c| {
            let pick = e.mem.alloc(0x14);
            e.mem.set_u32(pick + 0x10, 0xdead_beef);
            vec![pick, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn caster_world() {
    Diff::new(entry!(0x0062_1440,cast::caster_world(Ptr) -> u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let caster = e.mem.alloc(4);
            let phantom = e.mem.alloc(12);
            let object = e.mem.alloc(12);
            let mode = c.word(0);
            let world = if mode == 3 { 0x1234_5678 } else { 0 };
            e.mem.set_u32(caster, if mode > 0 { phantom } else { 0 });
            e.mem
                .set_u32(phantom + 8, if mode > 1 { object } else { 0 });
            e.mem.set_u32(object + 8, world);
            e.register_double(0x0062_1480, move |_, args| {
                assert_ne!(mode, 0);
                assert_eq!(args, [world]);
                0xcafe_babeu32.into_ret()
            });
            vec![caster]
        })
        .run()
        .assert_same();
}

#[test]
fn should_ragdoll() {
    Diff::new(entry!(0x0062_c3c0,cast::should_ragdoll(Ptr,Ptr) -> bool))
        .goes_by_address(&[0x0062_4b70])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 8, 0x40, 0x48, 0x148]),
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let flags = c.word(1);
            let reference = if mode == 0 { 0 } else { e.mem.alloc(4) };
            let node = e.mem.alloc(8);
            if reference != 0 {
                let table = e.mem.alloc(0x234);
                e.mem.set_u32(reference, table);
                for (offset, active) in [(0x100, mode >= 2), (0x22c, mode == 2), (0x230, mode == 3)]
                {
                    let callback = 0x0f01_5000 + offset;
                    e.mem.set_u32(table + offset, callback);
                    e.register_double(callback, move |_, args| {
                        assert_eq!(args[0], reference);
                        if offset == 0x22c {
                            assert_eq!(args, [reference, 0]);
                            assert!(mode >= 2);
                        }
                        if offset == 0x230 {
                            assert!(mode >= 3);
                        }
                        (0xab00u32 | u32::from(active)).into_ret()
                    });
                }
            }
            e.register_double(0x0062_4b70, move |_, args| {
                assert!(!matches!(mode, 2 | 3));
                assert_eq!(args, [node, 0x48]);
                flags.into_ret()
            });
            vec![reference, node]
        })
        .run()
        .assert_same();
}

#[test]
fn filtered_hit() {
    Diff::new(entry!(0x0062_a320, cast::filtered_hit(Ptr, Ptr, Ptr)))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[
            Input::Of(&[0x1234_0008, 0x1234_ff88, 0x1235_0008, 0x1235_0009]),
            Input::Of(&[
                0x3eff_ffff,
                0x3f00_0000,
                0x3f00_0001,
                0x3f80_0000,
                0x7f80_0001,
            ]),
            Input::Of(&[0x3f00_0000, 0xffc0_0001]),
            Input::Flag,
        ])
        .max_cases(80)
        .setup(|e, c| {
            let collector = e.mem.alloc(0x80);
            e.mem.set_f32(collector + 0x20, 1.);
            e.mem.set_u32(collector + 0x70, 0x1234_0008);
            e.mem.set_u32(collector + 0x74, c.word(2));
            let hit = e.mem.alloc(32);
            for offset in (0..32).step_by(4) {
                e.mem.set_u32(hit + offset, 0xdead_0000 + offset);
            }
            e.mem.set_u32(hit + 16, c.word(1));
            let root = e.mem.alloc(32);
            e.mem.set_u32(root + 28, c.word(0));
            let body = if c.word(3) == 0 {
                root
            } else {
                let child = e.mem.alloc(32);
                e.mem.set_u32(child + 4, 0x1212);
                e.mem.set_u32(child + 12, root);
                child
            };
            vec![collector, body, hit]
        })
        .run()
        .assert_same();
}
