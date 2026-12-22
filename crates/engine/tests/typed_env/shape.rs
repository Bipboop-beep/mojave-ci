use super::*;
use env::shape;

fn shape_with_keys(e: &mut Engine, key: Option<u32>, result: u32) -> u32 {
    let shape = e.mem.alloc(12);
    let held = e.mem.alloc(20);
    let table = e.mem.alloc(16);
    e.mem.set_u32(shape + 8, held);
    e.mem.set_u32(held + 16, table);
    let slot = if key.is_some() { 12 } else { 8 };
    e.mem.set_u32(table + slot, 0x0f01_4110);
    e.register_double(0x0f01_4110, move |_, args| {
        assert_eq!(args[0], held + 16);
        assert_eq!(&args[1..], key.as_slice());
        result.into_ret()
    });
    shape
}

#[test]
fn first_key() {
    Diff::new(entry!(0x0062_b480, shape::first_key(Ptr) -> u32))
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x8000_0001, u32::MAX])])
        .setup(|e, c| vec![shape_with_keys(e, None, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn next_key() {
    Diff::new(entry!(0x0062_b4b0, shape::next_key(Ptr,u32) -> u32))
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[
            Input::Of(&[0, 0x8000_0001, u32::MAX]),
            Input::Of(&[1, u32::MAX]),
        ])
        .setup(|e, c| vec![shape_with_keys(e, Some(c.word(0)), c.word(1)), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn default_rotation() {
    Diff::new(entry!(0x0062_aad0, shape::default_rotation() -> u32))
        .setup(|_, _| vec![])
        .run()
        .assert_same();
}

#[test]
fn build_transform() {
    Diff::new(entry!(0x0062_aae0, shape::build_transform(Ptr,Ptr,Ptr) -> Ptr))
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0x3f00_0000, 0x8000_0000, 0x7f80_0123]),
        ])
        .setup(|e, c| {
            e.map(0x010c_7000, 8192);
            for offset in [0, 4, 8, 12] {
                e.mem.set_u32(
                    0x010c_8770 + offset,
                    if offset == 4 { 0 } else { 0x8000_0000 },
                );
                e.mem.set_u32(
                    0x010c_8780 + offset,
                    if offset == 0 { 0 } else { 0x8000_0000 },
                );
            }
            e.mem.set_f32(0x010c_7180, 1.);
            let transform = e.mem.alloc(0x60);
            let rotation = if c.word(0) == 1 {
                transform + 48
            } else {
                transform + 64
            };
            let translation = if c.word(0) == 2 {
                transform + 44
            } else {
                transform + 80
            };
            for (i, bits) in [c.word(1), 0x8000_0000, 0x3f00_0000, 0x3f80_0000]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(rotation + 4 * i as u32, bits);
                e.mem.set_f32(translation + 4 * i as u32, i as f32);
            }
            e.register_double(0x0062_1990, move |_, args| {
                assert_eq!(args, [transform]);
                Ret::default()
            });
            vec![transform, rotation, translation]
        })
        .run()
        .assert_same();
}

#[test]
fn arrow_target() {
    Diff::new(entry!(0x0062_a670, shape::arrow_target(Ptr) -> u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0xdead_beef])])
        .setup(|e, c| {
            let element = e.mem.alloc(0x8c);
            e.mem.set_u32(element + 0x88, c.word(0));
            vec![element]
        })
        .run()
        .assert_same();
}

#[test]
fn inner_shape() {
    Diff::new(entry!(0x0062_be70, shape::inner_shape(Ptr) -> u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x8000_0010])])
        .setup(|e, c| {
            let object = e.mem.alloc(0x38);
            e.mem.set_u32(object + 0x30, 0xdead_beef);
            e.mem.set_u32(object + 0x34, c.word(0));
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn wind_random() {
    Diff::new(entry!(0x0062_e910, shape::wind_random(Ptr, f32) -> f32))
        .goes_by_address(&[0x0047_6b70])
        .inputs(&[Input::Of(&[
            0,
            0x8000_0000,
            1,
            0xbf80_0000,
            0x7f80_0000,
            0x7f80_0001,
            0xffc0_1234,
        ])])
        .setup(|e, c| {
            let limit = c.word(0);
            let upper = if limit == 0x7f80_0001 {
                0x7fc0_0001
            } else {
                limit
            };
            e.register_double(0x0047_6b70, move |_, args| {
                assert_eq!(args, [upper ^ 0x8000_0000, upper]);
                (-0.625f32).into_ret()
            });
            vec![0, limit]
        })
        .run()
        .assert_same();
}

#[test]
fn collidable_reference() {
    Diff::new(entry!(0x0062_b4e0, shape::collidable_reference(Ptr) -> Ptr))
        .goes_by_address(&[0x00c7_fa90, 0x0056_f930])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let mode = c.word(0);
            let collidable = if mode == 0 { 0 } else { e.mem.alloc(32) };
            let node = if mode < 2 { 0 } else { e.mem.alloc(12) };
            e.register_double(0x00c7_fa90, move |_, args| {
                assert_ne!(collidable, 0);
                assert_eq!(args, [collidable]);
                node.into_ret()
            });
            e.register_double(0x0056_f930, move |_, args| {
                assert_ne!(node, 0);
                assert_eq!(args, [node]);
                (if mode == 3 { 0xdead_beefu32 } else { 0 }).into_ret()
            });
            vec![collidable]
        })
        .run()
        .assert_same();
}

#[test]
fn dynamic_mass() {
    Diff::new(entry!(0x0062_ab20, shape::dynamic_mass(Ptr) -> f64))
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .inputs(&[Input::Of(&[0, 1, 4, 5]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let body = e.mem.alloc(12);
            let held = e.mem.alloc(0x200);
            let motion = e.mem.alloc(4);
            let kind = c.word(0);
            e.mem.set_u32(body + 8, if kind == 0 { 0 } else { held });
            e.mem.set_u8(held + 0xe8, kind as u8);
            e.mem.set_u32(held + 0x1f8, motion);
            let value = [
                -0.0,
                1.0000000596046448,
                f64::INFINITY,
                f64::from_bits(0xfff0_0000_2010_0000),
            ][c.word(1) as usize];
            e.register_double(0x004b_4ea0, move |_, args| {
                assert_eq!(kind, 1);
                assert_eq!(args, [held]);
                (value as f32).into_ret()
            });
            e.register_double(0x00c8_6430, move |_, args| {
                assert!(kind >= 4);
                assert_eq!(args, [motion]);
                value.into_ret()
            });
            vec![body]
        })
        .goes_by_address(&[0x004b_4ea0])
        .run()
        .assert_same();
}
