use super::*;
use env::view;

#[test]
fn construct() {
    Diff::new(entry!(0x0063_19e0,view::construct(Ptr)->Ptr))
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::scene::SCENE)
        .setup(|e, _| {
            let caster = e.mem.alloc(12);
            for offset in [0, 4, 8] {
                e.mem.set_u32(caster + offset, 0xdead_beef);
            }
            vec![caster]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x0063_1a50, view::destroy(Ptr)))
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            reference_counts(e);
            let caster = e.mem.alloc(12);
            let object = e.mem.alloc(8);
            let table = e.mem.alloc(8);
            e.mem.set_u32(object, table);
            e.mem.set_u32(table + 4, 0x0f01_7000);
            e.mem.set_u32(object + 4, c.word(0));
            e.mem
                .set_u32(caster, if c.word(0) == 0 { 0 } else { object });
            e.register_double(0x0f01_7000, move |e, a| {
                assert_eq!(a, [object]);
                assert_eq!(e.mem.u32(object + 4), 0);
                Ret::default()
            });
            vec![caster]
        })
        .run()
        .assert_same();
}

#[test]
fn set_group() {
    Diff::new(entry!(0x0063_1c50, view::set_group(Ptr, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::scripts::SCRIPTS)
        .goes_by_address(&[0x0043_b4f0, 0x0062_6cb0])
        .inputs(&[Input::Of(&[0, 0x1234, 0xdead_beef])])
        .setup(|e, c| {
            let caster = e.mem.alloc(12);
            let group = c.word(0);
            e.mem.set_u32(caster, 0x1234);
            e.register_double(0x0043_b4f0, move |e, a| {
                assert_eq!(a[0], 0x1234);
                e.mem.set_u32(a[1], 0x8888_7788);
                e.mem.set_u32(caster, 0x5678);
                a[1].into_ret()
            });
            e.register_double(0x0062_6cb0, move |e, a| {
                assert_eq!(a, [0x5678, (group << 16) | 0x7788]);
                assert_eq!(e.mem.u32(caster + 8), group);
                Ret::default()
            });
            vec![caster, group]
        })
        .run()
        .assert_same();
}

#[test]
fn set_world() {
    Diff::new(entry!(0x0063_1ca0, view::set_world(Ptr, Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::scene::SCENE)
        .goes_by_address(&[0x00ca_bb00, 0x00c6_8e30])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let caster = e.mem.alloc(12);
            let phantom = e.mem.alloc(12);
            let table = e.mem.alloc(0xa0);
            let world = if c.word(1) == 0 { 0 } else { e.mem.alloc(16) };
            e.mem
                .set_u32(caster, if c.word(0) == 0 { 0 } else { phantom });
            e.mem.set_u32(phantom, table);
            e.mem.set_u32(table + 0x9c, 0x0f01_7010);
            e.register_double(0x0f01_7010, move |e, a| {
                assert_eq!(a, [phantom, world]);
                e.mem.set_u32(caster, 0x5555);
                Ret::default()
            });
            e.register_double(0x00c6_8e30, move |_, a| {
                assert_eq!(a, [world, 0x5555, 0x1958_ad56]);
                Ret::default()
            });
            vec![caster, world]
        })
        .run()
        .assert_same();
}

#[test]
fn initialize() {
    Diff::new(entry!(0x0063_1ab0, view::initialize(Ptr, f32, u32)))
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x00aa_13e0,
            0x0056_e950,
            0x0056_e090,
            0x004a_39f0,
            0x0056_e120,
            0x0056_e2d0,
            0x0056_ea90,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0x3f80_0000, 0x8000_0000, 0x7f80_0123]),
            Input::Of(&[0, 0x1234_5678]),
        ])
        .setup(|e, c| {
            reference_counts(e);
            let caster = e.mem.alloc(12);
            let failures = c.word(0);
            let group = c.word(2);
            let radius = c.word(1);
            e.register_double(0x00aa_13e0, move |e, a| {
                let mask = match a[0] {
                    0x14 => 1,
                    0x18 => 2,
                    _ => unreachable!(),
                };
                (if failures & mask == 0 {
                    e.mem.alloc(a[0])
                } else {
                    0
                })
                .into_ret()
            });
            e.register_double(0x0056_e950, move |e, a| {
                assert_eq!(
                    a[1],
                    if radius == 0x7f80_0123 {
                        0x7fc0_0123
                    } else {
                        radius
                    }
                );
                assert_eq!(a[2], 1);
                e.mem.set_u32(a[0] + 8, 0x1234);
                a[0].into_ret()
            });
            e.register_double(0x0056_e090, |_, a| a[0].into_ret());
            e.register_double(0x0056_e120, |e, a| {
                e.mem.set_u32(a[0], 0x1122);
                Ret::default()
            });
            e.register_double(0x0056_e2d0, move |e, a| {
                assert_eq!(e.mem.u32(a[1]), (group << 16) | 0x28);
                assert_eq!(
                    e.mem.u32(a[1] + 4),
                    if failures & 1 == 0 { 0x1234 } else { 0 }
                );
                assert_eq!(e.mem.u32(a[1] + 0x20), 0x1122);
                a[0].into_ret()
            });
            e.register_double(0x0056_ea90, move |e, _| {
                assert_eq!(e.mem.u8(caster + 4), 1);
                assert_eq!(e.mem.u32(caster + 8), group);
                assert_eq!(e.mem.u32(caster) == 0, failures & 2 != 0);
                Ret::default()
            });
            vec![caster, radius, group]
        })
        .run()
        .assert_same();
}

pub(super) fn reference_counts(e: &mut Engine) {
    for (address, delta) in [(0x00fd_f1c0, 1), (0x00fd_f1c4, u32::MAX)] {
        e.register_double(address, move |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(delta);
            e.mem.set_u32(a[0], count);
            count.into_ret()
        });
    }
}

#[test]
fn copy_transform() {
    Diff::new(entry!(0x0063_2b40,view::copy_transform(Ptr,Ptr)->Ptr))
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[Input::Of(&[0, 4, 16, 64]), Input::Flag])
        .setup(|e, c| {
            let base = e.mem.alloc(128);
            for i in 0..32 {
                e.mem.set_u32(base + 4 * i, 0x7f80_0001 + i);
            }
            let other = base + c.word(0);
            let (dest, source) = if c.word(1) == 0 {
                (base, other)
            } else {
                (other, base)
            };
            e.register_double(0x0062_1990, move |_, a| {
                assert_eq!(a, [dest]);
                dest.into_ret()
            });
            e.register_double(0x004a_3f10, |e, a| {
                let mut bytes = [0; 16];
                e.mem.read(a[1], &mut bytes);
                e.mem.write(a[0], &bytes);
                a[0].into_ret()
            });
            vec![dest, source]
        })
        .goes_by_address(&[0x0062_1990])
        .run()
        .assert_same();
}
