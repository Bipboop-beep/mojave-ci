//! Differential fixtures for Havok triangle and weapon shapes.
use engine as _;
mod support_21_adds_the_cross_product_to_the_base_contact {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_adds_the_cross_product_to_the_base_contact;
    use engine_typed::havok::HAVOK;
    fn put_floats_00ca0c40(e: &mut Engine, addr: u32, values: [f32; 4]) {
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(addr + 4 * i as u32, *value);
        }
    }

    #[test]
    fn adds_the_cross_product_to_the_base() {
        Diff::new(entry!(0x00ca_0c40, support_21_adds_the_cross_product_to_the_base_contact::adds_the_cross_product_to_the_base(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let this = e.mem.alloc(0x200);
        put_floats_00ca0c40(e, this + 0x140, [1.0, 1.0, 1.0, 0.0]);
        put_floats_00ca0c40(e, this + 0x1b0, [10.0, 20.0, 30.0, 40.0]);
        put_floats_00ca0c40(e, this + 0x1c0, [0.0, 0.0, 2.0, 5.0]);
        let point = e.mem.alloc(16);
        put_floats_00ca0c40(e, point, [4.0+case.word(0) as f32, 6.0, 1.0, 7.0]);
        let out = e.mem.alloc(16);
args![Ptr::<()>::new(this),
                Ptr::<()>::new(point),
                Ptr::<()>::new(out)].to_vec()
}).run().assert_same();
    }
}
mod hkorienthingedbodyaction_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::hkorienthingedbodyaction_conversion;
    const ACOS: u32 = 0x00c7_4a70;

    const APPLY_SLOT: u32 = 0x54;

    const HALF: u32 = 0x0101_6248;

    const PREPARE_BODY: u32 = 0x00c9_c1d0;

    const SIGN_MASK: u32 = 0x0101_7d10;

    const SQUARE_BIAS: u32 = 0x010c_71e0;

    const THREE: u32 = 0x0101_7718;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, address: u32, lanes: Vec4) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }

    const SLOT_DOUBLE: u32 = 0x0900_0054;

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn step_info(e: &mut Engine, step: f32) -> u32 {
        let info = e.mem.alloc(0x10);
        e.mem.set_f32(info + 0xc, step);
        info
    }

    #[test]
    fn hk_orient_hinged_body_action_apply_action() {
        Diff::new(entry!(
            0x00d2_ad50,
            hkorienthingedbodyaction_conversion::hk_orient_hinged_body_action_apply_action(
                u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let reference: Vec4 = [0.0, 1.0, 0.0, 0.0];
            for (address, bits) in [
                (SQUARE_BIAS, (-0.5f32).to_bits()),
                (SQUARE_BIAS + 4, (-0.5f32).to_bits()),
                (SQUARE_BIAS + 8, (-0.5f32).to_bits()),
                (SQUARE_BIAS + 12, (-0.5f32).to_bits()),
                (ZERO, 0),
                (THREE, 3.0f32.to_bits()),
                (HALF, 0.5f32.to_bits()),
                (SIGN_MASK, 0x7fff_ffff),
            ] {
                e.map(address, 4);
                e.mem.set_u32(address, bits);
            }
            e.register(PREPARE_BODY, nothing);
            e.register(ACOS, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0])).acos(),
                ..Ret::default()
            });
            let record = e.mem.alloc(0x10);
            e.register_double(SLOT_DOUBLE, move |e, a| {
                for lane in 0..4 {
                    let value = e.mem.u32(a[1] + 4 * lane);
                    e.mem.set_u32(record + 4 * lane, value);
                }
                Ret::default()
            });
            let body = e.mem.alloc(0x200);
            let slot_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(slot_vtable + APPLY_SLOT, SLOT_DOUBLE);
            e.mem.set_u32(body + 0xe0, slot_vtable);
            store_vec(e, body + 0x160, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, body + 0x1c0, [1.0, 2.0, 3.0, 4.0]);
            let this = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0x18, body);
            store_vec(e, this + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, this + 0x30, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, this + 0x40, reference);
            e.mem.set_f32(this + 0x50, 2.0);
            e.mem.set_f32(this + 0x54, 3.0);
            e.mem.set_u8(this + 0x5c, 1);
            let (this, _, _) = (this, body, record);
            e.mem.set_u8(this + 0x5c, 0);
            let info = step_info(e, 0.5 + case.word(0) as f32);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpackednitristripsshape_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::hkpackednitristripsshape_conversion;
    use engine_typed::havok::HAVOK;
    fn shape_with_data(e: &mut Engine) -> (u32, u32) {
        let shape = e.mem.alloc(0xb0);
        let data = e.mem.alloc(0x30);
        e.mem.set_u32(shape + 0x84, data);
        (shape, data)
    }

    #[test]
    fn hk_packed_ni_tri_strips_shape_get_next_key() {
        Diff::new(entry!(
            0x00ca_35d0,
            hkpackednitristripsshape_conversion::hk_packed_ni_tri_strips_shape_get_next_key(Ptr, u32) -> u32
        ))
            .family(&HAVOK)
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                let (shape, data) = shape_with_data(e);
                let sub_parts = e.mem.alloc(0x24);
                let triangles = e.mem.alloc(0x50);
                e.mem.set_u32(data + 8, 10);
                e.mem.set_u16(data + 0x10, 3);
                e.mem.set_u32(data + 0x14, triangles);
                e.mem.set_u32(data + 0x24, sub_parts);
                for (part, count) in [3u32, 4, 5].into_iter().enumerate() {
                    e.mem.set_u32(sub_parts + 12 * part as u32 + 4, count);
                }
                e.mem.set_u16(triangles + 6 * 8, 7);
                e.mem.set_u16(triangles + 9 * 8, 3);
                let key = [9u32, 8, 0x0100_0005, 0x0200_0005][case.word(0) as usize];
                let container = shape + 0x10;
                args![container, key].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hknitristripsshape_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::hknitristripsshape_dispatch;
    use engine_typed::havok::HAVOK;
    const FREE_BUFFER: u32 = 0x00aa_10f0;

    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

    const OPERATOR_DELETE: u32 = 0x0040_1030;

    const RAW_ALLOCATE: u32 = 0x00aa_1070;

    const DELETE_SLOT: u32 = 0x0900_0004;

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

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    const GET_STRIP_LISTS: u32 = 0x00a7_5f10;

    pub(crate) fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, ref_count);
        e.mem.set_u32(vtable + 4, delete_slot);
        object
    }

    fn array(e: &mut Engine, capacity: u32, entries: &[(u32, u32)]) -> u32 {
        let array = e.mem.alloc(0x20);
        let data = e.mem.alloc(8 * capacity.max(1));
        e.mem.set_u32(array + 4, data);
        e.mem.set_u32(array + 8, capacity);
        e.mem.set_u32(array + 0xc, entries.len() as u32);
        let filled = entries.iter().filter(|p| **p != (0, 0)).count();
        e.mem.set_u32(array + 0x10, filled as u32);
        e.mem.set_u32(array + 0x14, 3);
        for (i, (pointer, extra)) in entries.iter().enumerate() {
            e.mem.set_u32(data + 8 * i as u32, *pointer);
            e.mem.set_u32(data + 8 * i as u32 + 4, *extra);
        }
        array
    }

    #[test]
    fn a_triangle_is_degenerate_when_two_indices_match() {
        Diff::new(entry!(0x00ca_4520, hknitristripsshape_dispatch::a_triangle_is_degenerate_when_two_indices_match(Ptr, u32) -> bool))
            .family(&HAVOK)
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,2,3,4])]).setup(|e, c| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let indices = e.mem.alloc(0x20);
                for (i, v) in [0u16, 1, 2, 3, 4, 5, 5, 6, 7].iter().enumerate() {
                    e.mem.set_u16(indices + 2 * i as u32, *v);
                }
                let lengths = e.mem.alloc(8);
                e.mem.set_u16(lengths, 5);
                e.mem.set_u16(lengths + 2, 4);
                let data = e.mem.alloc(0x60);
                e.mem.set_u16(data + 0x40, 5);
                e.mem.set_u16(data + 0x44, 2);
                e.mem.set_u32(data + 0x48, lengths);
                e.register_double(GET_STRIP_LISTS, move |_, a| {
                    assert_eq!(a[0], data);
                    Ret {
                        eax: indices,
                        ..Ret::default()
                    }
                });
                let table = e.mem.alloc(8);
                e.mem.set_u32(table, data);
                let shape = e.mem.alloc(0xb0);
                e.mem.set_u32(shape + 0x98, table);
                e.mem.set_u32(shape + 0xa0, 1);
                let (shape, _) = (shape, shape + 0x10);
                args![shape,c.word(0)].to_vec()
            })
            .goes_by_address(&[0x00a7_5f10])
            .run()
            .assert_same();
    }

    #[test]
    fn ni_t_large_array_hk_ni_tri_strips_data_remove_all() {
        Diff::new(entry!(
            0x00ca_4b20,
            hknitristripsshape_dispatch::ni_t_large_array_hk_ni_tri_strips_data_remove_all(u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            interlocked_doubles(e);
            e.register(DELETE_SLOT, nothing);
            e.register(RAW_ALLOCATE, |e, a| {
                let block = e.mem.alloc(a[0]);
                for offset in (0..a[0]).step_by(4) {
                    e.mem.set_u32(block + offset, 0);
                }
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            e.register(FREE_BUFFER, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(OPERATOR_DELETE, nothing);

            let first = ni_object(e, 1, DELETE_SLOT);
            let second = ni_object(e, 2, DELETE_SLOT);
            let array = array(e, 4, &[(first, 1), (0, 5), (second, 2 + case.word(0))]);
            args![array].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpackednitristripsshape_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::hkpackednitristripsshape_dispatch;
    use engine_typed::havok::HAVOK;
    const DATA_BASE_CONSTRUCT: u32 = 0x00a5_d3a0;

    const DATA_BASE_DESTRUCT: u32 = 0x00a5_d3d0;

    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

    const DELETE_SLOT: u32 = 0x0900_0004;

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

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    pub(crate) fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, ref_count);
        e.mem.set_u32(vtable + 4, delete_slot);
        object
    }

    #[test]
    fn the_shape_destructor_releases_the_data_and_ends_with_its_vtables() {
        Diff::new(entry!(0x00ca_3b90, hkpackednitristripsshape_dispatch::the_shape_destructor_releases_the_data_and_ends_with_its_vtables(u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                interlocked_doubles(e);
                e.register(DELETE_SLOT, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(DATA_BASE_CONSTRUCT, nothing);
                e.register(DATA_BASE_DESTRUCT, nothing);
                e.register(HEAP_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[0]),
                    ..Ret::default()
                });
                e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(1)),
                    ..Ret::default()
                });

                let data = ni_object(e, 2+case.word(0),  DELETE_SLOT);
                let this = e.mem.alloc(0xb0);
                e.mem.set_u32(this + 0x84, data);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_21_a_record_copy_follows_the_chains_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_a_record_copy_follows_the_chains_dispatch;
    use engine_typed::havok::HAVOK;
    #[test]
    fn a_record_copy_follows_the_chains() {
        Diff::new(entry!(
            0x00cb_d700,
            support_21_a_record_copy_follows_the_chains_dispatch::a_record_copy_follows_the_chains(
                u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let source = e.mem.alloc(0x40);
            let a1 = e.mem.alloc(0x10);
            let a2 = e.mem.alloc(0x10);
            let b0 = e.mem.alloc(0x10);
            let b1 = e.mem.alloc(0x10);
            let b2 = e.mem.alloc(0x10);
            for (node, next, marker) in [
                (a1, a2, 11),
                (a2, 0, 12),
                (b0, b1, 21),
                (b1, b2, 22),
                (b2, 0, 23),
            ] {
                e.mem.set_u32(node + 0xc, next);
                e.mem.set_u32(node + 4, marker);
            }
            e.mem.set_u32(source, 0x1234);
            e.mem.set_u32(source + 0x1c, 0x5678 + case.word(0));
            e.mem.set_u32(source + 0x20, a1);
            e.mem.set_u32(source + 0x24, b0);
            let destination = e.mem.alloc(0x80);
            args![source, destination].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod weaponobject_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::weaponobject_dispatch;
    use engine_typed::havok::HAVOK;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    const MAKE_IDENTITY: u32 = 0x00a8_6bf0;

    const TRANSFORM_MULTIPLY: u32 = 0x0062_c250;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn answer_word(e: &Engine, address: u32) -> Ret {
        ret(e.mem.u32(address))
    }

    const EMPTY_STRING: u32 = 0x0109_b220;

    const INTERN_STRING: u32 = 0x00a5_b690;

    const SET_MOTION: u32 = 0x00c6_a350;

    const UPDATE_WITH_DATA: u32 = 0x00a5_9c60;

    const RECORD: u32 = 0x0900_1000;

    const SLOT_BASE: u32 = 0x0900_0000;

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

    fn object_with_slots(e: &mut Engine, size: u32, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(size);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        for &slot in slots {
            with_slot(e, object, slot);
        }
        object
    }

    fn with_slot(e: &mut Engine, object: u32, slot: u32) {
        let vtable = e.mem.u32(object);
        e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
        e.register(SLOT_BASE + slot, nothing);
    }

    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    #[test]
    fn get_transform_recursive() {
        Diff::new(entry!(
            0x00c8_84c0,
            weaponobject_dispatch::get_transform_recursive(u32, u32, u32)
        ))
        .family(&HAVOK)
        .goes_by_address(&[0x00a8_6bf0, 0x0062_c250])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register_double(MAKE_IDENTITY, |e, a| {
                for word in 0..13 {
                    e.mem.set_u32(a[0] + 4 * word, 1);
                }
                Ret::default()
            });
            e.register_double(TRANSFORM_MULTIPLY, |e, a| {
                for word in 0..13 {
                    let left = e.mem.u32(a[0] + 4 * word);
                    let right = e.mem.u32(a[2] + 4 * word);
                    e.mem.set_u32(a[1] + 4 * word, left * 10 + right);
                }
                ret(a[1])
            });
            let root = e.mem.alloc(0x80);
            let first = e.mem.alloc(0x80);
            let second = e.mem.alloc(0x80);
            e.mem.set_u32(first + 0x18, root);
            e.mem.set_u32(second + 0x18, first);
            e.mem.set_u32(first + 0x34, 3);
            e.mem.set_u32(second + 0x34, 5 + case.word(0));
            let out = e.mem.alloc(0x40);
            let node = [0u32, root, second][case.word(0) as usize];
            args![node, root, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn weapon_object_update_chain() {
        Diff::new(entry!(
            0x00c8_8810,
            weaponobject_dispatch::weapon_object_update_chain(u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            interlocked_doubles(e);
            e.register(INTERN_STRING, |e, _| answer_word(e, RECORD));
            e.register(UPDATE_WITH_DATA, nothing);
            e.register(SET_MOTION, nothing);
            e.map(RECORD, 0x40);
            e.map(EMPTY_STRING, 4);
            e.mem.set_u32(EMPTY_STRING, 0x1234);
            let text = e.mem.alloc(0x10);
            e.mem.set_u32(text, 1);
            e.mem.set_u32(RECORD, text + 8);
            let this = object_with_slots(e, 0x100, &[0xc]);
            let owner = object_with_slots(e, 0x100, &[0x9c]);
            e.register(SLOT_BASE + 0xc, |e, a| answer_word(e, a[0] + 0x20));
            e.register(SLOT_BASE + 0x9c, |e, a| answer_word(e, a[0] + 0x20));
            let found = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x20, owner);
            e.mem.set_u32(owner + 0x20, found);
            let parent = e.mem.alloc(0xb0);
            let children = e.mem.alloc(0x10);
            let first = e.mem.alloc(0x40);
            let second = e.mem.alloc(0x40);
            let field = object_with_slots(e, 0x100, &[0xa8]);
            e.mem.set_u32(found + 0x18, parent);
            e.mem.set_u16(parent + 0xa6, 3 - case.word(0) as u16);
            e.mem.set_u32(parent + 0xa0, children);
            e.mem.set_u32(children, first);
            e.mem.set_u32(children + 4, second);
            e.mem.set_u32(first + 0x1c, field);
            args![this, 0u32].to_vec()
        })
        .goes_by_address(&[0x00a5_9c60, 0x00c6_a350])
        .run()
        .assert_same();
    }
}
mod hknitristripsshape_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::hknitristripsshape_link;
    const BOX_FOURTH_LANE: u32 = 0x0101_1d78;

    const BOX_START_HIGH: u32 = 0x0104_e148;

    const BOX_START_LOW: u32 = 0x0104_da48;

    const FREE_BUFFER: u32 = 0x00aa_10f0;

    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

    const OPERATOR_DELETE: u32 = 0x0040_1030;

    const RAW_ALLOCATE: u32 = 0x00aa_1070;

    const SHAPE_BASE_CONSTRUCT: u32 = 0x00d2_1410;

    const DELETE_SLOT: u32 = 0x0900_0004;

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

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    #[test]
    fn hk_ni_tri_strips_shape_hk_ni_tri_strips_shape() {
        Diff::new(entry!(0x00ca_4bc0, hknitristripsshape_link::hk_ni_tri_strips_shape_hk_ni_tri_strips_shape(u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{




        interlocked_doubles(e);
        e.register(DELETE_SLOT, nothing);
        e.register(RAW_ALLOCATE, |e, a| {
            let block = e.mem.alloc(a[0]);
            for offset in (0..a[0]).step_by(4) {
                e.mem.set_u32(block + offset, 0);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        e.register(FREE_BUFFER, nothing);
        e.register(MEMORY_DEALLOCATE, nothing);
        e.register(OPERATOR_DELETE, nothing);

        e.register(SHAPE_BASE_CONSTRUCT, nothing);
        for (address, bits) in [
            (BOX_START_LOW, 0x7f7f_ffeeu32),
            (BOX_START_HIGH, 0xff7f_ffee),
            (BOX_FOURTH_LANE, 0x3f80_0000),
        ] {
            e.map(address, 4);
            e.mem.set_u32(address, bits);
        }
        let first = ni_object(e, 1, DELETE_SLOT);
        let second = ni_object(e, 1, DELETE_SLOT);
        let info = e.mem.alloc(0x40);
        let entries = e.mem.alloc(16);
        e.mem.set_u32(entries, first);
        e.mem.set_u32(entries + 4, 10);
        e.mem.set_u32(entries + 8, second);
        e.mem.set_u32(entries + 12, 20);
        e.mem.set_u32(info + 4, 0x7f80_0001);
        e.mem.set_u32(info + 0xc, entries);
        e.mem.set_u32(info + 0x14, 2-case.word(0));
        for lane in 0..4 {
            e.mem.set_u32(info + 0x20 + 4 * lane, 0x100 + lane);
        }
        let this = e.mem.alloc(0xc0);
args![this, info].to_vec()
}).goes_by_address(&[0x00ca_47f0,0x00ca_49a0]).goes_by_address(&[0x00d2_1410])
.run().assert_same();
    }
}
mod weaponobject_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::weaponobject_link;
    const ADD_ACTION_CONSTRAINT: u32 = 0x00c8_ef80;

    const ADD_ACTION_CONSTRAINT_TO_WORLD: u32 = 0x00c8_dac0;

    const ADD_TO_ENTITY: u32 = 0x0056_d2c0;

    const BODY_IN_WORLD: u32 = 0x008c_ffa0;

    const BODY_VALUE: u32 = 0x0051_7630;

    const CINFO_CREATE_DATA: u32 = 0x00ca_a3f0;

    const CINFO_SET_BODIES: u32 = 0x009b_a320;

    const CINFO_SET_DATA: u32 = 0x00c8_9ac0;

    const COLLISION_FILTER_OF: u32 = 0x0043_b4f0;

    const CONSTRAINT_GET_HK_WORLD: u32 = 0x00c8_9a00;

    const CONSTRAINT_INIT: u32 = 0x00c8_9dd0;

    const FIND_NEXT_COLLISION_OBJECT: u32 = 0x00c8_02d0;

    const GET_CONTROLLER: u32 = 0x00a5_c570;

    const INSTANCE_COUNT_BASE: u32 = 0x0126_8188;

    const INSTANCE_COUNT_CLASS: u32 = 0x0126_8318;

    const LIMIT_MAXIMUM: u32 = 0x0101_e2bc;

    const LIMIT_MINIMUM: u32 = 0x0105_0de4;

    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

    const MODE_PREDICATE: u32 = 0x00c8_cce0;

    const NI_TO_HAVOK_TRANSFORM: u32 = 0x0056_df80;

    const NODE_CLEANUP: u32 = 0x004e_e840;

    const OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;

    const RENORMALIZE: u32 = 0x00cb_2fc0;

    const RTTI_CAST_STATIC: u32 = 0x0065_3270;

    const RTTI_CONSTRAINT: u32 = 0x0126_818c;

    const RTTI_WORLD_OBJECT: u32 = 0x0126_8158;

    const SET_COLLISION_FILTER: u32 = 0x0062_6cb0;

    const SET_IN_WORLD_SPACE: u32 = 0x00cb_8b60;

    const WORLD_OBJECT_GET_HK_WORLD: u32 = 0x00c8_7a40;

    const WORLD_OF: u32 = 0x0062_1480;

    const HINGE_DATA: u32 = 0x0900_2000;

    struct Hinge {
        node_a: u32,
    }

    const RECORD: u32 = 0x0900_1000;

    const SLOT_BASE: u32 = 0x0900_0000;

    const WORLD: u32 = 0xdead_0001;

    fn answer_word(e: &Engine, address: u32) -> Ret {
        ret(e.mem.u32(address))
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

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn object_with_slots(e: &mut Engine, size: u32, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(size);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        for &slot in slots {
            with_slot(e, object, slot);
        }
        object
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn scope_word(e: &mut Engine) -> u32 {
        e.tls() + SCOPE_WORD
    }

    fn with_slot(e: &mut Engine, object: u32, slot: u32) {
        let vtable = e.mem.u32(object);
        e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
        e.register(SLOT_BASE + slot, nothing);
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    const AT_EXIT: u32 = 0x00ec_658f;

    const BACKPACK_GUARD: u32 = 0x0126_8178;

    const BACKPACK_HANDLE: u32 = 0x0126_8174;

    const FIND_BY_TEXT: u32 = 0x00c4_b310;

    const GET_OBJECT_BY_NAME: u32 = 0x00c4_b470;

    const INTERN_STRING: u32 = 0x00a5_b690;

    const RTTI_CAST: u32 = 0x0065_3290;

    #[test]
    fn weapon_object_constrain() {
        Diff::new(entry!(
            0x00c8_8a40,
            weaponobject_link::weapon_object_constrain(u32, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            interlocked_doubles(e);
            e.register(NODE_CLEANUP, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(SLOT_BASE + 4, nothing);
            e.register(FIND_NEXT_COLLISION_OBJECT, |e, a| {
                answer_word(e, a[0] + 0x30)
            });
            e.register(CONSTRAINT_GET_HK_WORLD, |_, _| ret(1));
            e.register(WORLD_OBJECT_GET_HK_WORLD, |_, _| ret(1));
            e.register(CINFO_CREATE_DATA, |e, a| {
                e.mem.set_u32(a[0] + 4, HINGE_DATA);
                Ret::default()
            });
            e.register(BODY_VALUE, |e, a| answer_word(e, a[0] + 0x34));
            e.register(MODE_PREDICATE, |e, a| ret(e.mem.u32(a[0]) & 1));
            e.register(GET_CONTROLLER, |e, a| answer_word(e, a[0] + 0x40));
            e.register(CINFO_SET_BODIES, nothing);
            e.register(NI_TO_HAVOK_TRANSFORM, nothing);
            e.register(RENORMALIZE, nothing);
            e.register(SET_IN_WORLD_SPACE, |e, a| {
                for lane in 0..4 {
                    let value = e.mem.u32(a[4] + 4 * lane);
                    e.mem.set_u32(RECORD + 4 * lane, value);
                }
                let first = e.mem.u32(a[1]);
                let last = e.mem.u32(a[1] + 0x3c);
                let second = e.mem.u32(a[2]);
                e.mem.set_u32(RECORD + 0x10, first);
                e.mem.set_u32(RECORD + 0x14, last);
                e.mem.set_u32(RECORD + 0x18, second);
                Ret::default()
            });
            e.register(HEAP_ALLOCATE, |e, _| {
                let block = e.mem.alloc(0x10);
                ret(block)
            });
            e.register(OBJECT_CONSTRUCT, nothing);
            e.register(CONSTRAINT_INIT, nothing);
            e.register(ADD_ACTION_CONSTRAINT, nothing);
            e.register(COLLISION_FILTER_OF, |e, a| {
                let filter = e.mem.u32(a[0] + 0x30);
                e.mem.set_u32(a[1], filter);
                ret(a[1])
            });
            e.register(SET_COLLISION_FILTER, nothing);
            e.register(WORLD_OF, |e, a| {
                if a[0] != 0 {
                    answer_word(e, RECORD + 0x20)
                } else {
                    Ret::default()
                }
            });
            e.register(RTTI_CAST_STATIC, |e, a| answer_word(e, a[1] + 0x30));
            e.register(BODY_IN_WORLD, |_, _| ret(1));
            e.register(ADD_TO_ENTITY, nothing);
            e.register(ADD_ACTION_CONSTRAINT_TO_WORLD, nothing);
            e.register(CINFO_SET_DATA, nothing);
            e.map(RECORD, 0x40);
            e.map(HINGE_DATA, 0x100);
            e.map(INSTANCE_COUNT_BASE, 4);
            e.map(INSTANCE_COUNT_CLASS, 4);
            e.map(LIMIT_MINIMUM, 4);
            e.map(LIMIT_MAXIMUM, 4);
            e.map(RTTI_CONSTRAINT, 8);
            e.map(RTTI_WORLD_OBJECT, 8);
            for (address, value) in [(ZERO_F32, 0.0f32), (THREE_F32, 3.0), (HALF_F32, 0.5)] {
                e.map(address, 4);
                e.mem.set_f32(address, value);
            }
            e.mem.set_f32(LIMIT_MINIMUM, -1.25);
            e.mem.set_f32(LIMIT_MAXIMUM, 1.75);
            e.mem.set_u32(RECORD + 0x20, WORLD);
            let rigid_a = e.mem.alloc(0x200);
            let rigid_b = e.mem.alloc(0x200);
            for word in 0..16 {
                e.mem.set_u32(rigid_a + 0xf0 + 4 * word, 0xa00 + word);
                e.mem.set_u32(rigid_b + 0xf0 + 4 * word, 0xb00 + word);
            }
            let body_a = object_with_slots(e, 0x100, &[0xe4, 0x94]);
            let body_b = object_with_slots(e, 0x100, &[0x94]);
            e.register(SLOT_BASE + 0x94, |e, a| answer_word(e, a[0] + 0x38));
            e.mem.set_u32(body_a + 8, rigid_a);
            e.mem.set_u32(body_b + 8, rigid_b);
            e.mem.set_u32(body_a + 0x30, 0xe0a0);
            e.mem.set_u32(body_b + 0x30, 0x1ff);
            e.mem.set_u32(body_b + 0x38, 0x5151);
            let node_a = object_with_slots(e, 0x100, &[0xc]);
            let node_b = e.mem.alloc(0x100);
            let axis_node = e.mem.alloc(0x100);
            let link = e.mem.alloc(0x100);
            let collision_a = e.mem.alloc(0x40);
            let collision_b = e.mem.alloc(0x40);
            e.mem.set_f32(axis_node + 0x68, 3.0);
            e.mem.set_f32(axis_node + 0x80, 4.0);
            e.mem.set_u32(collision_a + 8, axis_node);
            e.mem.set_u32(collision_a + 0x10, body_a);
            e.mem.set_u32(collision_b + 8, link);
            e.mem.set_u32(collision_b + 0x10, body_b);
            e.mem.set_u32(node_a + 0x30, collision_a);
            e.mem.set_u32(node_b + 0x30, collision_b);
            let hinge = Hinge { node_a };

            let word = scope_word(e);
            e.mem.set_u32(word, 7 + case.word(0));
            args![1u32, 0u32, hinge.node_a, 0u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn weapon_object_update_constraints() {
        Diff::new(entry!(
            0x00c8_9050,
            weaponobject_link::weapon_object_update_constraints(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_8a40])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register(FIND_BY_TEXT, |e, a| answer_word(e, a[0] + 0x30));
            e.register(GET_OBJECT_BY_NAME, |e, a| answer_word(e, a[0] + 0x34));
            e.register(INTERN_STRING, |_, _| ret(0x4242));
            e.register(AT_EXIT, nothing);
            e.register(FIND_NEXT_COLLISION_OBJECT, |_, _| Ret::default());
            e.register(RTTI_CAST, |_, _| Ret::default());
            e.map(BACKPACK_GUARD, 4);
            e.map(BACKPACK_HANDLE, 4);
            let root = e.mem.alloc(0x80);
            let weapon = e.mem.alloc(0x80);
            let backpack = e.mem.alloc(0x80);
            let first_parent = e.mem.alloc(0x80);
            let second_parent = e.mem.alloc(0x80);
            let inner = e.mem.alloc(0x20);
            let first_field = object_with_slots(e, 0x100, &[0x3c]);
            let second_field = object_with_slots(e, 0x100, &[0x3c]);
            e.register(SLOT_BASE + 0x3c, |e, a| answer_word(e, a[0] + 0x38));
            e.mem.set_u32(root + 0x30, weapon);
            e.mem.set_u32(root + 0x34, backpack);
            e.mem.set_u32(weapon + 0x18, first_parent);
            e.mem.set_u32(first_parent + 0x18, root);
            e.mem.set_u32(first_parent + 0x1c, first_field);
            e.mem.set_u32(backpack + 0x18, second_parent);
            e.mem.set_u32(second_parent + 0x18, root);
            e.mem.set_u32(second_parent + 0x1c, second_field);
            e.mem.set_u32(second_field + 0x38, inner);
            e.mem.set_u32(inner + 0x10, 1);
            args![0u32, 0x11u32 + case.word(0), root, 1u32].to_vec()
        })
        .goes_by_address(&[0x00ec_658f])
        .goes_by_address(&[FIND_BY_TEXT, GET_OBJECT_BY_NAME])
        .run()
        .assert_same();
    }
}
mod support_21_a_missing_array_changes_nothing_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_a_missing_array_changes_nothing_object;
    use engine_typed::havok::HAVOK;
    fn setup(e: &mut Engine, rows: i32, columns: i32, values: &[f32]) -> u32 {
        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(12 * values.len() as u32 + 12);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_f32(data + 12 * i as u32 + 8, *v);
        }
        e.mem.set_u32(this + 0x30, data);
        e.mem.set_i32(this + 0x10, rows);
        e.mem.set_i32(this + 0x14, columns);
        e.mem.set_f32(this + 0x34, 100.0);
        this
    }

    #[test]
    fn a_missing_array_changes_nothing() {
        Diff::new(entry!(
            0x00ca_fef0,
            support_21_a_missing_array_changes_nothing_object::a_missing_array_changes_nothing(u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = setup(e, 2, 2, &[1.0 + case.word(0) as f32; 4]);
            e.mem.set_u32(this + 0x30, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_21_copies_the_two_words_of_the_inner_object_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_copies_the_two_words_of_the_inner_object_object;
    use engine_typed::havok::HAVOK;
    const FILL_BASE: u32 = 0x00c8_79e0;

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    #[test]
    fn copies_the_two_words_of_the_inner_object() {
        Diff::new(entry!(
            0x00c8_a800,
            support_21_copies_the_two_words_of_the_inner_object_object::copies_the_two_words_of_the_inner_object(u32, u32)
        ))
        .family_with_doubles(&HAVOK)
        .goes_by_address(&[0x00c8_79e0])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register_double(FILL_BASE, nothing);
            let this = e.mem.alloc(0x20);
            let inner = e.mem.alloc(0x20);
            let redirected = e.mem.alloc(0x20);
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(inner + 0x18, 0x1111_2222);
            e.mem.set_u32(inner + 0x1c, 0x3333_4444);
            e.mem.set_u32(redirected + 0x1c, 0x5555_6666);
            match case.word(0) {
                0 => {
                    e.mem.set_u32(this + 8, inner);
                    args![this, out].to_vec()
                }
                1 => {
                    e.mem.set_u32(this + 8, inner);
                    e.mem.set_u32(inner + 0x18, redirected);
                    e.mem.set_u32(inner + 0x1c, 0x9999_aaaa);
                    args![this, this + 4].to_vec()
                }
                2 => {
                    e.mem.set_u32(this + 8, 0);
                    e.mem.set_u32(out + 4, 0xaaaa);
                    e.mem.set_u32(out + 8, 0xbbbb);
                    args![this, out].to_vec()
                }
                _ => {
                    e.mem.set_u32(out + 4, 0xcccc);
                    e.mem.set_u32(out + 8, 0xdddd);
                    args![0u32, out].to_vec()
                }
            }
        })
        .run()
        .assert_same();
    }
}
mod weaponobject_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::weaponobject_object;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const FIND_NEXT_COLLISION_OBJECT: u32 = 0x00c8_02d0;

    const GATHER_RIGID_BODIES: u32 = 0x00c8_0930;

    const GET_PROPERTY: u32 = 0x00c8_5ef0;

    const ROUTER_OBJECT: u32 = 0x0900_3000;

    fn answer_word(e: &Engine, address: u32) -> Ret {
        ret(e.mem.u32(address))
    }

    fn object_with_slots(e: &mut Engine, size: u32, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(size);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        for &slot in slots {
            with_slot(e, object, slot);
        }
        object
    }

    fn with_slot(e: &mut Engine, object: u32, slot: u32) {
        let vtable = e.mem.u32(object);
        e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
        e.register(SLOT_BASE + slot, nothing);
    }

    const SLOT_BASE: u32 = 0x0900_0000;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn weapon_object_update_child_rb3d() {
        Diff::new(entry!(
            0x00c8_91c0,
            weaponobject_object::weapon_object_update_child_rb3d(u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register(FIND_NEXT_COLLISION_OBJECT, |e, a| {
                answer_word(e, a[0] + 0x30)
            });
            e.register(GATHER_RIGID_BODIES, |e, a| {
                let data = e.mem.u32(a[0] + 0x34);
                let count = e.mem.u32(a[0] + 0x38);
                let capacity = e.mem.u32(a[0] + 0x3c);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 4, count);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            e.register(GET_PROPERTY, |e, a| {
                let holder = e.mem.u32(a[1] + 0x30);
                e.mem.set_u32(a[0], holder);
                ret(a[0])
            });
            e.register(MEMORY_ROUTER, |_, _| ret(ROUTER_OBJECT));
            e.map(ROUTER_OBJECT, 0x20);
            let allocator = object_with_slots(e, 0x100, &[0x10]);
            e.mem.set_u32(ROUTER_OBJECT + 0x10, allocator);
            let node = e.mem.alloc(0x80);
            let collision = e.mem.alloc(0x20);
            let body = e.mem.alloc(0x20);
            let own = e.mem.alloc(0x40);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(node + 0x30, collision);
            e.mem.set_u32(collision + 0x10, body);
            e.mem.set_u32(body + 8, own);
            e.mem.set_u32(node + 0x34, data);
            e.mem.set_u32(node + 0x38, 4);
            e.mem.set_u32(node + 0x3c, 4);
            let mut flagged = vec![];
            let mut items = vec![own];
            for _ in 0..3 {
                items.push(e.mem.alloc(0x40));
            }
            e.mem.set_u32(items[2 - case.word(0) as usize] + 8, 0x77);
            for (index, item) in items.iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, *item);
                let holder = e.mem.alloc(0x10);
                let target = e.mem.alloc(0x40);
                e.mem.set_u32(holder + 8, target);
                e.mem.set_u32(*item + 0x30, holder);
                flagged.push(target);
            }
            let this = e.mem.alloc(0x30);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpackednitristripsshape_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::hkpackednitristripsshape_record;
    use engine_typed::havok::HAVOK;
    fn shape_with_data(e: &mut Engine) -> (u32, u32) {
        let shape = e.mem.alloc(0xb0);
        let data = e.mem.alloc(0x30);
        e.mem.set_u32(shape + 0x84, data);
        (shape, data)
    }

    #[test]
    fn hk_packed_ni_tri_strips_shape_get_collision_filter_info() {
        Diff::new(entry!(0x00ca_3670, hkpackednitristripsshape_record::hk_packed_ni_tri_strips_shape_get_collision_filter_info(Ptr, u32) -> u32))
            .family(&HAVOK)
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[7,0x0100_0005,0x0200_0000,0xff00_0000])]).setup(|e,c|{let key=c.word(0);
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (shape, data) = shape_with_data(e);
                let sub_parts = e.mem.alloc(0x24);
                e.mem.set_u16(data + 0x10, 2);
                e.mem.set_u32(data + 0x24, sub_parts);
                e.mem.set_u32(sub_parts, 0x11);
                e.mem.set_u32(sub_parts + 0xc, 0x22);
                let container = shape + 0x10;
                args![container, key].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_21_a_triangle_of_the_first_strip_is_scaled_into_the_shape_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_a_triangle_of_the_first_strip_is_scaled_into_the_shape_record;
    use engine_typed::havok::triangle_and_weapon_shapes::TriStripsShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONSTRUCT_TRIANGLE_SHAPE: u32 = 0x00ca_39a0;

    const DATA_STRIP_COUNT: u32 = 0x44;

    const DATA_STRIP_LENGTHS: u32 = 0x48;

    const DATA_VERTICES: u32 = 0x20;

    const GET_STRIP_LISTS: u32 = 0x00a7_5f10;

    const VERTEX_SCALE: u32 = 0x0126_82c8;

    fn constructor_double(e: &mut Engine) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(vec![]));
        let sink = calls.clone();
        e.register_double(CONSTRUCT_TRIANGLE_SHAPE, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        calls
    }

    fn setup(e: &mut Engine, lists: &[u16]) -> Ptr<TriStripsShape> {
        e.map(0x0126_8000, 0x1000);
        e.set_global(VERTEX_SCALE, 2.0f32);
        let this: Ptr<TriStripsShape> = e.new_object();
        let table = e.mem.alloc(16);
        e.mem.set_u32(table + 12, 0xabcd);
        let data = e.mem.alloc(0x60);
        e.mem.set_u32(table + 8, data);
        e.set(this, TriStripsShape::m_entries, Ptr::new(table));
        e.set(this, TriStripsShape::m_scale_x, 1.0);
        e.set(this, TriStripsShape::m_scale_y, 10.0);
        e.set(this, TriStripsShape::m_scale_z, 100.0);
        e.set(this, TriStripsShape::m_scale_w, 5.0);
        e.set(this, TriStripsShape::m_radius, 0.25);
        let vertices = e.mem.alloc(12 * 8);
        for k in 0..8u32 {
            e.mem.set_f32(vertices + 12 * k, k as f32);
            e.mem.set_f32(vertices + 12 * k + 4, k as f32 + 0.5);
            e.mem.set_f32(vertices + 12 * k + 8, -(k as f32));
        }
        e.mem.set_u32(data + DATA_VERTICES, vertices);
        e.mem.set_u16(data + DATA_STRIP_COUNT, 2);
        let lengths = e.mem.alloc(4);
        e.mem.set_u16(lengths, 5);
        e.mem.set_u16(lengths + 2, 4);
        e.mem.set_u32(data + DATA_STRIP_LENGTHS, lengths);
        let strips = e.mem.alloc(2 * lists.len() as u32);
        for (i, index) in lists.iter().enumerate() {
            e.mem.set_u16(strips + 2 * i as u32, *index);
        }
        e.mem.set_u32(data + 0x4c, strips);
        e.register(GET_STRIP_LISTS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x4c),
            ..Ret::default()
        });
        this
    }

    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn a_triangle_of_the_first_strip_is_scaled_into_the_shape() {
        Diff::new(entry!(0x00ca_45b0, support_21_a_triangle_of_the_first_strip_is_scaled_into_the_shape_record::a_triangle_of_the_first_strip_is_scaled_into_the_shape(Ptr<TriStripsShape>, u32, Ptr) -> Ptr))

            .goes_by_address(&[0x00ca_39a0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let this = setup(e, &[0, 1, 2, 3, 4, 5, 6, 7, 1]);
                let _calls = constructor_double(e);
                let shape = e.mem.alloc(0x60);

                let key = 0x0010_0001u32-case.word(0);
                args![this, key, shape].to_vec()
            })
            .goes_by_address(&[0x00a7_5f10])
            .run()
            .assert_same();
    }
}
mod scalar_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::scalar_havok;
    use engine_typed::havok::HAVOK;
    fn record(e: &mut Engine, word: u32) -> u32 {
        let p = e.mem.alloc(0x400);
        for i in 0..0x100 {
            e.mem.set_u32(p + i * 4, word);
        }
        p
    }

    #[test]
    fn update_ragdoll_state() {
        Diff::new(entry!(
            0x00c7_47d0,
            scalar_havok::update_ragdoll_state(u32, u32)
        ))
        .family(&HAVOK)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
    }
}
mod hknormaltriangleshape_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::hknormaltriangleshape_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HALF_01016248: u32 = 0x0101_6248;

    const THREE_01017718: u32 = 0x0101_7718;

    const ZERO_01011D78: u32 = 0x0101_1d78;

    #[test]
    fn hk_normal_triangle_shape_cast_ray() {
        Diff::new(entry!(0x00d2_12d0, hknormaltriangleshape_scene::hk_normal_triangle_shape_cast_ray(Ptr, Ptr, Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let to: [f32; 3] = [0.0, 0.0, -2.0];
let hit: u8 = 1;


        for page in [0x0101_1000, 0x0101_6000, 0x0101_7000] {
            e.map(page, 0x1000);
        }
        e.set_global(ZERO_01011D78, 0.0f32);
        e.set_global(THREE_01017718, 3.0f32);
        e.set_global(HALF_01016248, 0.5f32);
        let mut slots = vec![0u32; 9];
        slots[8] = 0x0090_5000;
        e.put_vtable(0x0090_2000, &slots);
        let calls = Rc::new(RefCell::new(0usize));
        let counter = Rc::clone(&calls); let expected = 0x77+case.word(0);
        e.register_double(0x0090_5000, move |e, a| {
            *counter.borrow_mut() += 1;
            assert_eq!(a[3], expected);
            e.mem.set_u8(a[1], hit);
            Ret::default()
        });
        let this = e.mem.alloc(0x70);
        e.mem.set_u32(this, 0x0090_2000);
        e.mem.set_f32(this + 0x68, 1.0);
        let input = e.mem.alloc(0x20);
        for (i, v) in to.iter().enumerate() {
            e.mem.set_f32(input + 0x10 + 4 * i as u32, *v);
        }
        let result = e.mem.alloc(4);
        e.mem.set_u8(result, 0xee);
args![Ptr::<()>::new(this),
                Ptr::<()>::new(result),
                Ptr::<()>::new(input),
                0x77u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hknitristripsshape_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::hknitristripsshape_service;
    use engine_typed::havok::HAVOK;
    const FREE_BUFFER: u32 = 0x00aa_10f0;

    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

    const OPERATOR_DELETE: u32 = 0x0040_1030;

    const RAW_ALLOCATE: u32 = 0x00aa_1070;

    const DELETE_SLOT: u32 = 0x0900_0004;

    fn array(e: &mut Engine, capacity: u32, entries: &[(u32, u32)]) -> u32 {
        let array = e.mem.alloc(0x20);
        let data = e.mem.alloc(8 * capacity.max(1));
        e.mem.set_u32(array + 4, data);
        e.mem.set_u32(array + 8, capacity);
        e.mem.set_u32(array + 0xc, entries.len() as u32);
        let filled = entries.iter().filter(|p| **p != (0, 0)).count();
        e.mem.set_u32(array + 0x10, filled as u32);
        e.mem.set_u32(array + 0x14, 3);
        for (i, (pointer, extra)) in entries.iter().enumerate() {
            e.mem.set_u32(data + 8 * i as u32, *pointer);
            e.mem.set_u32(data + 8 * i as u32 + 4, *extra);
        }
        array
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

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    const GET_STRIP_LISTS: u32 = 0x00a7_5f10;

    #[test]
    fn ni_t_large_array_hk_ni_tri_strips_data_set_size() {
        Diff::new(entry!(
            0x00ca_47f0,
            hknitristripsshape_service::ni_t_large_array_hk_ni_tri_strips_data_set_size(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            interlocked_doubles(e);
            e.register(DELETE_SLOT, nothing);
            e.register(RAW_ALLOCATE, |e, a| {
                let block = e.mem.alloc(a[0]);
                for offset in (0..a[0]).step_by(4) {
                    e.mem.set_u32(block + offset, 0);
                }
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            e.register(FREE_BUFFER, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(OPERATOR_DELETE, nothing);

            let array = array(e, 4, &[]);
            args![array, 4u32 - case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00aa_1070, 0x00aa_10f0])
        .run()
        .assert_same();
    }

    #[test]
    fn the_next_valid_triangle_skips_degenerate_ones() {
        Diff::new(entry!(0x00ca_4ac0, hknitristripsshape_service::the_next_valid_triangle_skips_degenerate_ones(Ptr, u32) -> u32)).family(&HAVOK).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let indices = e.mem.alloc(0x20);
        for (i, v) in [0u16, 1, 2, 3, 4, 5, 5, 6, 7].iter().enumerate() {
            e.mem.set_u16(indices + 2 * i as u32, *v);
        }
        let lengths = e.mem.alloc(8);
        e.mem.set_u16(lengths, 5);
        e.mem.set_u16(lengths + 2, 4);
        let data = e.mem.alloc(0x60);
        e.mem.set_u16(data + 0x40, 5);
        e.mem.set_u16(data + 0x44, 2);
        e.mem.set_u32(data + 0x48, lengths);
        e.register_double(GET_STRIP_LISTS, move |_, a| {
            assert_eq!(a[0], data);
            Ret {
                eax: indices,
                ..Ret::default()
            }
        });
        let table = e.mem.alloc(8);
        e.mem.set_u32(table, data);
        let shape = e.mem.alloc(0xb0);
        e.mem.set_u32(shape + 0x98, table);
        e.mem.set_u32(shape + 0xa0, 1);
        let ( _, sub) = (shape, shape + 0x10);
args![sub, 2u32-case.word(0)].to_vec()
}).goes_by_address(&[0x00a7_5f10])
.run().assert_same();
    }
}
mod support_21_nothing_happens_without_a_limit_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_nothing_happens_without_a_limit_service;
    use engine_typed::havok::HAVOK;
    fn record(e: &mut Engine, value: f32) -> u32 {
        let record = e.mem.alloc(0x80);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_f32(record + 0x1c, value);
        e.mem.set_u32(record + 0x20, first);
        e.mem.set_u32(record + 0x24, second);
        record
    }

    #[test]
    fn nothing_happens_without_a_limit() {
        Diff::new(entry!(
            0x00cb_d7a0,
            support_21_nothing_happens_without_a_limit_service::nothing_happens_without_a_limit(
                u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let holder = e.mem.alloc(0x20);
            let item = record(e, 1.0 + case.word(0) as f32);
            args![item, holder].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpackednitristripsshape_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::hkpackednitristripsshape_state;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const DATA_BASE_CONSTRUCT: u32 = 0x00a5_d3a0;

    const DATA_BASE_DESTRUCT: u32 = 0x00a5_d3d0;

    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

    const DELETE_SLOT: u32 = 0x0900_0004;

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

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    const EMPTY_MAX_FILL: u32 = 0x0104_e148;

    const EMPTY_MIN_FILL: u32 = 0x0104_da48;

    const EMPTY_W_FILL: u32 = 0x0101_1d78;

    const SCALE: u32 = 0x90;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    fn box_constants(e: &mut Engine) {
        for (address, value) in [
            (EMPTY_MIN_FILL, 100.0f32),
            (EMPTY_MAX_FILL, -100.0),
            (EMPTY_W_FILL, 0.0),
        ] {
            e.map(address, 4);
            e.mem.set_f32(address, value);
        }
    }

    fn word(value: u32) -> Vec<u8> {
        value.to_le_bytes().to_vec()
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const SHAPE_COLLECTION_CONSTRUCT: u32 = 0x00d2_1410;

    pub(crate) fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, ref_count);
        e.mem.set_u32(vtable + 4, delete_slot);
        object
    }

    const READER_FUNCTION: u32 = 8;

    const READER_OBJECT: u32 = 0x24c;

    const WRITER_FUNCTION: u32 = 0xc;

    const WRITER_OBJECT: u32 = 0x250;

    fn capture(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u8>>>> {
        let written = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&written);
        e.register_double(TRANSFER_DOUBLE, move |e, a| {
            let bytes = (0..a[2]).map(|i| e.mem.u8(a[1] + i)).collect();
            sink.borrow_mut().push(bytes);
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
        written
    }

    fn data_object(e: &mut Engine, compressed: bool) -> u32 {
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 8, 2);
        e.mem.set_u32(this + 0xc, 3);
        e.mem.set_u16(this + 0x10, 2);
        let triangles = e.mem.alloc(16);
        let vertices = e.mem.alloc(36);
        let parts = e.mem.alloc(24);
        e.mem.set_u32(this + 0x14, triangles);
        e.mem.set_u32(this + 0x18, vertices);
        e.mem.set_u32(this + 0x24, parts);
        e.mem.set_u8(triangles, 0x11);
        e.mem.set_u8(vertices, 0x22);
        e.mem.set_u8(parts, 0x33);
        if compressed {
            let packed = e.mem.alloc(18);
            e.mem.set_u8(packed, 0x44);
            e.mem.set_u32(this + 0x20, packed);
        }
        this
    }

    fn stream(e: &mut Engine, version: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x300);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object + READER_FUNCTION, TRANSFER_DOUBLE);
        e.mem.set_u32(object + WRITER_FUNCTION, TRANSFER_DOUBLE);
        e.mem.set_u32(stream + 4, version);
        e.mem.set_u32(stream + READER_OBJECT, object);
        e.mem.set_u32(stream + WRITER_OBJECT, object);
        (stream, object)
    }

    const TRANSFER_DOUBLE: u32 = 0x0900_0c00;

    fn feed(e: &mut Engine, chunks: Vec<Vec<u8>>) {
        let queue = Rc::new(RefCell::new(std::collections::VecDeque::from(chunks)));
        e.register_double(TRANSFER_DOUBLE, move |e, a| {
            let chunk = queue.borrow_mut().pop_front().unwrap_or_default();
            for (i, byte) in chunk.iter().enumerate().take(a[2] as usize) {
                e.mem.set_u8(a[1] + i as u32, *byte);
            }
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
    }

    fn old_record(first: u32, second: u32) -> Vec<u8> {
        let mut bytes = word(first);
        bytes.extend(word(second));
        bytes.extend([0xee; 12]);
        bytes
    }

    #[test]
    fn the_transform_setter_copies_the_transform_and_grows_the_box_over_the_vertices() {
        Diff::new(entry!(0x00ca_36a0, hkpackednitristripsshape_state::the_transform_setter_copies_the_transform_and_grows_the_box_over_the_vertices(u32, u32)))

            .goes_by_address(&[0x00c7_f640]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                interlocked_doubles(e);
                e.register(DELETE_SLOT, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(DATA_BASE_CONSTRUCT, nothing);
                e.register(DATA_BASE_DESTRUCT, nothing);
                e.register(HEAP_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[0]),
                    ..Ret::default()
                });
                e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(1)),
                    ..Ret::default()
                });

                box_constants(e);
                e.register(SET_TRANSFORMED_POS, |e, a| {
                    let x = e.mem.f32(a[2]) + 1.0;
                    e.mem.set_f32(a[0], x);
                    for lane in 1..4 {
                        let value = e.mem.f32(a[2] + 4 * lane);
                        e.mem.set_f32(a[0] + 4 * lane, value);
                    }
                    Ret::default()
                });
                let this = e.mem.alloc(0xb0);
                let data = e.mem.alloc(0x30);
                let vertices = e.mem.alloc(36);
                e.mem.set_u32(this + 0x84, data);
                e.mem.set_u32(data + 0xc, 3);
                e.mem.set_u32(data + 0x18, vertices);
                let points = [[0.0f32, 1.0, 2.0], [-3.0, 4.0, 0.5], [2.0, -1.0, 8.0]];
                for (i, point) in points.iter().enumerate() {
                    for (lane, value) in point.iter().enumerate() {
                        e.mem
                            .set_f32(vertices + 12 * i as u32 + 4 * lane as u32, *value);
                    }
                }
                store_vec(e, this + SCALE, [2.0, 1.0, 1.0, 5.0]);
                let transform = e.mem.alloc(0x40);
                for word in 0..16 {
                    e.mem.set_f32(transform + 4 * word, word as f32+case.word(0) as f32);
                }
                args![this, transform].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_packed_ni_tri_strips_shape_hk_packed_ni_tri_strips_shape() {
        Diff::new(entry!(0x00ca_39f0, hkpackednitristripsshape_state::hk_packed_ni_tri_strips_shape_hk_packed_ni_tri_strips_shape(u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                interlocked_doubles(e);
                e.register(DELETE_SLOT, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(DATA_BASE_CONSTRUCT, nothing);
                e.register(DATA_BASE_DESTRUCT, nothing);
                e.register(HEAP_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[0]),
                    ..Ret::default()
                });
                e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1].max(1)),
                    ..Ret::default()
                });

                box_constants(e);
                e.register(SHAPE_COLLECTION_CONSTRUCT, nothing);
                let data = ni_object(e, 1, DELETE_SLOT);
                let info = e.mem.alloc(0x30);
                e.mem.set_u32(info + 4, data);
                e.mem.set_u32(info + 8, 0x7f80_0001);
                for lane in 0..4 {
                    e.mem.set_f32(info + 0x10 + 4 * lane, 1.0 + lane as f32);
                }
                let this = e.mem.alloc(0xb0);
                e.mem.set_u32(this + 0x84, 0x1234+case.word(0));
                args![this, info].to_vec()
            })
            .goes_by_address(&[0x00d2_1410])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_packed_ni_tri_strips_shape_copy_cinfo() {
        Diff::new(entry!(
            0x00ca_3b20,
            hkpackednitristripsshape_state::hk_packed_ni_tri_strips_shape_copy_cinfo(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            interlocked_doubles(e);
            e.register(DELETE_SLOT, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(DATA_BASE_CONSTRUCT, nothing);
            e.register(DATA_BASE_DESTRUCT, nothing);
            e.register(HEAP_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(1)),
                ..Ret::default()
            });

            let shape_data = ni_object(e, 3, DELETE_SLOT);
            let info_data = ni_object(e, 1, DELETE_SLOT);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x84, shape_data);
            e.mem.set_f32(this + 0xa0, 0.25);
            for lane in 0..4 {
                e.mem.set_f32(
                    this + 0x90 + 4 * lane,
                    5.0 + case.word(0) as f32 + lane as f32,
                );
            }
            let info = e.mem.alloc(0x30);
            e.mem.set_u32(info + 4, info_data);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_packed_ni_tri_strips_data_save_binary() {
        Diff::new(entry!(
            0x00ca_3dc0,
            hkpackednitristripsshape_state::hk_packed_ni_tri_strips_data_save_binary(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            interlocked_doubles(e);
            e.register(DELETE_SLOT, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(DATA_BASE_CONSTRUCT, nothing);
            e.register(DATA_BASE_DESTRUCT, nothing);
            e.register(HEAP_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(1)),
                ..Ret::default()
            });

            let _written = capture(e);
            let (stream, _object) = stream(e, 0x22);
            let this = data_object(e, case.word(0) != 0);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_packed_ni_tri_strips_data_load_binary() {
        Diff::new(entry!(
            0x00ca_3f10,
            hkpackednitristripsshape_state::hk_packed_ni_tri_strips_data_load_binary(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            interlocked_doubles(e);
            e.register(DELETE_SLOT, nothing);
            e.register(MEMORY_DEALLOCATE, nothing);
            e.register(DATA_BASE_CONSTRUCT, nothing);
            e.register(DATA_BASE_DESTRUCT, nothing);
            e.register(HEAP_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            e.register(MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1].max(1)),
                ..Ret::default()
            });

            feed(
                e,
                vec![
                    word(2),
                    old_record(0xa1, 0xa2),
                    old_record(0xb1, 0xb2),
                    word(3),
                    vec![0x55 + case.word(0) as u8; 36],
                    vec![2, 0],
                    vec![0x66; 24],
                ],
            );
            let (stream, _object) = stream(e, 0x20);
            let this = e.mem.alloc(0x30);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_21_a_known_body_is_not_added_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_a_known_body_is_not_added_state;
    const ADD_BODY_PAIR: u32 = 0x00cb_7550;

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    #[test]
    fn a_known_body_is_not_added() {
        Diff::new(entry!(
            0x00cb_9810,
            support_21_a_known_body_is_not_added_state::a_known_body_is_not_added(u32, u32, u32)
        ))
        .goes_by_address(&[ADD_BODY_PAIR])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let (count, slot, matching) =
                [(3i32, 2u32, true), (3, 0, false), (0, 0, false)][case.word(0) as usize];

            e.register_double(ADD_BODY_PAIR, |e, _| {
                let word = e.tls() + SCOPE_WORD;
                assert_eq!(e.mem.u32(word), 0x10);
                Ret::default()
            });
            let end = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            e.mem.set_u32(second + 0xc, end);
            let this = e.mem.alloc(0x20);
            let records = e.mem.alloc(16 * count.max(1) as u32);
            e.mem.set_u32(this + 8, records);
            e.mem.set_i32(this + 0xc, count);
            if matching {
                e.mem.set_u32(records + 16 * slot + 8, end);
            }

            args![this, 0x11u32 + case.word(0), second].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_21_creates_the_block_and_tells_the_parent_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_creates_the_block_and_tells_the_parent_state;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ATTACH_BLOCK: u32 = 0x00c9_ecb0;

    const BLOCK_CONSTRUCT: u32 = 0x0056_e0b0;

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
    fn creates_the_block_and_tells_the_parent() {
        Diff::new(entry!(0x00cc_2a00, support_21_creates_the_block_and_tells_the_parent_state::creates_the_block_and_tells_the_parent(u32, u32) -> u32))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                allocator_doubles(e);
                e.register_double(BLOCK_CONSTRUCT, |e, _| {
                    let word = e.tls() + SCOPE_WORD;
                    assert_eq!(e.mem.u32(word), 0x10);
                    Ret::default()
                });
                e.register_double(ATTACH_BLOCK, |_, _| Ret::default());
                let this = e.mem.alloc(0x20);
                let flag = e.mem.alloc(4);
                match case.word(0) {
                    0 => e.mem.set_u32(this + 8, 0x4444),
                    1 => e.mem.set_u32(this + 8, 0),
                    _ => {
                        e.mem.set_u32(this + 8, 0x4444);
                        e.mem.set_u32(this + 0xc, 0x5555);
                    }
                }
                args![this, flag].to_vec()
            })
            .goes_by_address(&[0x0056_e0b0, 0x00c9_ecb0])
            .run()
            .assert_same();
    }
}
mod support_21_folds_the_transformed_points_and_grows_the_box_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_folds_the_transformed_points_and_grows_the_box_state;
    const BOX_FOURTH_LANE: u32 = 0x0101_1d78;

    const BOX_START_HIGH: u32 = 0x0104_e148;

    const BOX_START_LOW: u32 = 0x0104_da48;

    const FLOAT_MAX_DOUBLE: u32 = 0x0104_e138;

    const NEARLY_EQUAL: u32 = 0x00cb_2160;

    const TRANSFORM_POINT: u32 = 0x00c7_f640;

    const VERTEX_SCALE: u32 = 0x0126_82c8;

    fn read_lanes(e: &Engine, address: u32) -> [f32; 4] {
        [0, 1, 2, 3].map(|lane| e.mem.f32(address + 4 * lane))
    }

    fn write_lanes(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *value);
        }
    }

    #[test]
    fn folds_the_transformed_points_and_grows_the_box() {
        Diff::new(entry!(0x00ca_4280, support_21_folds_the_transformed_points_and_grows_the_box_state::folds_the_transformed_points_and_grows_the_box(Ptr, u32, f32, Ptr)))

            .goes_by_address(&[0x00cb_2160,0x00c7_f640]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let equal: u8 = 0;

                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.mem.set_f32(BOX_START_LOW, 3.0e38);
                e.mem.set_f32(BOX_START_HIGH, -3.0e38);
                e.mem.set_f32(BOX_FOURTH_LANE, 0.0);
                e.mem.set_f32(VERTEX_SCALE, 2.0);
                e.mem.set_f64(FLOAT_MAX_DOUBLE, f64::from(f32::MAX));
                e.register_double(NEARLY_EQUAL, move |e, a| {
                    e.mem.set_u8(a[1], equal);
                    Ret {
                        eax: a[1],
                        ..Ret::default()
                    }
                });
                e.register_double(TRANSFORM_POINT, |e, a| {
                    let v = read_lanes(e, a[2]);
                    write_lanes(e, a[0], v.map(|lane| lane + 10.0));
                    Ret::default()
                });
                let this = e.mem.alloc(0x100);
                e.mem.set_f32(this + 0x60, 1.0);
                write_lanes(e, this + 0x60, [1.0, 2.0, 3.0, 4.0]);
                write_lanes(e, this + 0x70, [5.0, 6.0, 7.0, 8.0]);
                write_lanes(e, this + 0x80, [1.0, 1.0, 1.0, 1.0]);
                e.mem.set_f32(this + 0x90, 0.5);
                let points = e.mem.alloc(0x40);
                for (i, v) in [1.0f32, 2.0, 3.0, -1.0, 0.0, 5.0].into_iter().enumerate() {
                    e.mem.set_f32(points + 4 * i as u32, v);
                }
                let record = e.mem.alloc(0x40);
                e.mem.set_u32(record + 0x20, points);
                e.mem.set_u16(record + 8, 2);
                let list = e.mem.alloc(0x10);
                e.mem.set_u32(list, record);
                e.mem.set_u32(this + 0x98, list);
                e.mem.set_u32(this + 0xa0, 1);
                let bounds = e.mem.alloc(0x20);

                args![this, 0x1000u32, 0.25f32+case.word(0) as f32, bounds].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_21_reads_the_data_size_into_a_temporary_buffer_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_reads_the_data_size_into_a_temporary_buffer_state;
    use engine_typed::havok::HAVOK;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

    const READ_FUNCTION: u32 = 8;

    const SIZE_SLOT: u32 = 0xa8;

    const STREAM_READER: u32 = 0x24c;

    const READ_DOUBLE: u32 = 0x0900_1000;

    const SIZE_DOUBLE: u32 = 0x0900_00a8;

    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    pub(crate) const SCOPE_WORD: u32 = 0x2b4;

    #[test]
    fn reads_the_data_size_into_a_temporary_buffer() {
        Diff::new(entry!(0x00cc_c2f0, support_21_reads_the_data_size_into_a_temporary_buffer_state::reads_the_data_size_into_a_temporary_buffer(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.register_double(SIZE_DOUBLE, |e, _| {
                    let word = e.tls() + SCOPE_WORD;
                    assert_eq!(e.mem.u32(word), 0x10);
                    Ret {
                        eax: 0x30,
                        ..Ret::default()
                    }
                });
                e.register_double(MEMORY_MANAGER_ALLOCATE, |_, _| Ret {
                    eax: 0x6000,
                    ..Ret::default()
                });
                e.register_double(READ_DOUBLE, |_, _| Ret {
                    eax: 0x28,
                    ..Ret::default()
                });
                e.register_double(MEMORY_DEALLOCATE, |_, _| Ret::default());
                let this = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x200);
                e.mem.set_u32(this, table);
                e.mem.set_u32(table + SIZE_SLOT, SIZE_DOUBLE);
                let stream = e.mem.alloc(0x260);
                let reader = e.mem.alloc(0x20);
                e.mem.set_u32(stream + STREAM_READER, reader);
                e.mem.set_u32(reader + READ_FUNCTION, READ_DOUBLE);
                e.mem.set_u32(reader + 4, 100);
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 9+case.word(0));
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five_state;
    const ARRAY_APPEND: u32 = 0x00b5_c360;

    const BUDGET_SECONDS: u32 = 0x0126_82b4;

    const COLLECT_EXTRAS: u32 = 0x00ca_1080;

    const COLLECT_NODES: u32 = 0x00ca_0f00;

    const COPY_SYSTEMS: u32 = 0x00ca_0e60;

    const CREATE_RAGDOLL_INSTANCE: u32 = 0x00ce_a810;

    const CREATE_SKELETON: u32 = 0x00ca_21c0;

    const DESTROY_SYSTEM: u32 = 0x00ca_2020;

    const DETECTOR_CONSTRUCT: u32 = 0x00d1_fa50;

    const DETECTOR_RESET: u32 = 0x00d1_fa20;

    const EXTRAS_VTABLE: u32 = 0x0104_e190;

    const FLOAT_TO_INT64: u32 = 0x00ec_62f6;

    const GATHER_BODIES: u32 = 0x00ca_1f00;

    const GET_TIMER: u32 = 0x00aa_4d80;

    const KEPT_VTABLE: u32 = 0x010c_7310;

    const LOWER_START: u32 = 0x0104_da48;

    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

    const MILLISECONDS: u32 = 0x0101_7b70;

    const NODES_VTABLE: u32 = 0x0107_1aec;

    const NO_OP: u32 = 0x00a2_9680;

    const PHANTOM_CONSTRUCT: u32 = 0x0056_e550;

    const REORDER_FOR_RAGDOLL: u32 = 0x00ce_a030;

    const TICK_SCALE: u32 = 0x011a_c39c;

    const UPPER_START: u32 = 0x0104_e148;

    const ALLOCATE_SLOT: u32 = 0x0900_0004;

    const ALLOCATOR_OBJECT: u32 = 0x0900_3100;

    const ALLOCATOR_VTABLE: u32 = 0x0900_3200;

    const DETECTOR_RECORD: u32 = RECORD + 0x80;

    const EXTRAS_FREE: u32 = 0x0900_0c08;

    const FREE_SLOT: u32 = 0x0900_0010;

    const INSTANCE_RESULT: u32 = RECORD + 8;

    const KEPT_ALLOCATE: u32 = 0x0900_0b04;

    const KEPT_FREE: u32 = 0x0900_0b08;

    const MARK_SLOT: u32 = 0x0900_00c4;

    const NODES_FREE: u32 = 0x0900_0a08;

    const PHANTOM_RECORD: u32 = RECORD + 0x40;

    const PHANTOM_SLOT: u32 = 0x0900_009c;

    const PHANTOM_VTABLE: u32 = 0x0900_5000;

    const RECORD: u32 = 0x0900_1000;

    const REORDER_RESULT: u32 = RECORD;

    const ROOT_COUNT: u32 = RECORD + 0x10;

    const ROUTER_CURSOR: u32 = 0x0800_0000;

    const ROUTER_OBJECT: u32 = 0x0900_3000;

    const SHAPE_SLOT: u32 = 0x0900_003c;

    const SKELETON_RESULT: u32 = RECORD + 4;

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn roots(e: &mut Engine, nodes: &[u32]) {
        e.mem.set_u32(ROOT_COUNT, nodes.len() as u32);
        for (index, root) in nodes.iter().enumerate() {
            e.mem.set_u32(ROOT_COUNT + 4 + 4 * index as u32, *root);
        }
    }

    fn util(e: &mut Engine, systems: &[u32]) -> u32 {
        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(4 * systems.len().max(1) as u32);
        for (index, system) in systems.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *system);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, systems.len() as u32);
        this
    }

    fn word(e: &Engine, address: u32) -> Ret {
        ret(e.mem.u32(address))
    }

    pub(crate) const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    pub(crate) const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn without_nodes_the_attempt_flag_is_raised_and_given_up_after_five() {
        Diff::new(entry!(0x00ca_2ad0, support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five_state::without_nodes_the_attempt_flag_is_raised_and_given_up_after_five(u32, u32, u32) -> bool))

            .goes_by_address(&[0x00ca_0e60]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                for (address, len) in [
                    (RECORD, 0x100),
                    (ROUTER_OBJECT, 0x40),
                    (ALLOCATOR_OBJECT, 0x20),
                    (ALLOCATOR_VTABLE, 0x40),
                    (PHANTOM_VTABLE, 0x100),
                    (BUDGET_SECONDS, 4),
                    (MILLISECONDS, 8),
                    (TICK_SCALE, 4),
                    (LOWER_START, 4),
                    (UPPER_START, 4),
                ] {
                    e.map(address, len);
                }
                e.mem.set_u32(ROUTER_OBJECT, ROUTER_CURSOR);
                e.mem.set_u32(ROUTER_OBJECT + 0x10, ALLOCATOR_OBJECT);
                e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE_SLOT);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_SLOT);
                e.mem.set_u32(PHANTOM_VTABLE + 0x9c, PHANTOM_SLOT);
                e.mem.set_f32(BUDGET_SECONDS, 0.5);
                e.mem.set_f64(MILLISECONDS, 1000.0);
                e.mem.set_f32(TICK_SCALE, 2.0);
                e.mem.set_f32(LOWER_START, 1.0e30);
                e.mem.set_f32(UPPER_START, -1.0e30);
                e.put_vtable(NODES_VTABLE, &[0, 0, NODES_FREE]);
                e.put_vtable(KEPT_VTABLE, &[0, KEPT_ALLOCATE, KEPT_FREE]);
                e.put_vtable(EXTRAS_VTABLE, &[0, 0, EXTRAS_FREE]);
                e.register(MEMORY_ROUTER, |_, _| ret(ROUTER_OBJECT));
                e.register(ALLOCATE_SLOT, |e, a| {
                    let block = e.mem.alloc(a[1]);
                    ret(block)
                });
                e.register(KEPT_ALLOCATE, |e, a| {
                    let block = e.mem.alloc(4 * a[1]);
                    ret(block)
                });
                for slot in [
                    FREE_SLOT,
                    PHANTOM_SLOT,
                    MARK_SLOT,
                    NODES_FREE,
                    KEPT_FREE,
                    EXTRAS_FREE,
                ] {
                    e.register(slot, nothing);
                }
                e.register(SHAPE_SLOT, |e, a| {
                    for lane in 0..8 {
                        let value = e.mem.u32(a[1] + 4 * lane);
                        e.mem.set_u32(a[2] + 4 * lane, value);
                    }
                    Ret::default()
                });
                e.register(COLLECT_NODES, |e, a| {
                    let count = e.mem.u32(ROOT_COUNT);
                    if count == 0 {
                        return Ret::default();
                    }
                    let data = e.mem.alloc(4 * count.max(1));
                    for index in 0..count {
                        let root = e.mem.u32(ROOT_COUNT + 4 + 4 * index);
                        e.mem.set_u32(data + 4 * index, root);
                    }
                    e.mem.set_u32(a[2] + 4, data);
                    e.mem.set_u32(a[2] + 8, count);
                    e.mem.set_u32(a[2] + 0xc, count);
                    Ret::default()
                });
                e.register(GATHER_BODIES, |e, a| {
                    let data = e.mem.u32(a[1] + 0x30);
                    let count = e.mem.u32(a[1] + 0x34);
                    let parents = e.mem.u32(a[1] + 0x38);
                    e.mem.set_u32(a[2], data);
                    e.mem.set_u32(a[2] + 4, count);
                    e.mem.set_u32(a[3] + 4, parents);
                    Ret::default()
                });
                e.register(COLLECT_EXTRAS, nothing);
                e.register(REORDER_FOR_RAGDOLL, |e, _| word(e, REORDER_RESULT));
                e.register(CREATE_SKELETON, |e, _| word(e, SKELETON_RESULT));
                e.register(CREATE_RAGDOLL_INSTANCE, |e, _| word(e, INSTANCE_RESULT));
                e.register(PHANTOM_CONSTRUCT, |e, a| {
                    let filter = e.mem.u32(a[1]);
                    e.mem.set_u32(PHANTOM_RECORD, filter);
                    for lane in 0..8 {
                        let value = e.mem.u32(a[1] + 0x20 + 4 * lane);
                        e.mem.set_u32(PHANTOM_RECORD + 4 + 4 * lane, value);
                    }
                    e.mem.set_u32(a[0], PHANTOM_VTABLE);
                    ret(a[0])
                });
                e.register(DETECTOR_CONSTRUCT, |e, a| {
                    for index in 0..3 {
                        let value = e.mem.u32(a[1] + 4 * index);
                        e.mem.set_u32(DETECTOR_RECORD + 4 * index, value);
                    }
                    ret(a[0])
                });
                e.register(DETECTOR_RESET, nothing);
                e.register(ARRAY_APPEND, |e, a| {
                    if e.mem.u32(a[0] + 4) == 0 {
                        let data = e.mem.alloc(64);
                        e.mem.set_u32(a[0] + 4, data);
                        e.mem.set_u32(a[0] + 0xc, 16);
                    }
                    let size = e.mem.u32(a[0] + 8);
                    e.mem.set_u32(a[0] + 8, size + 1);
                    ret(size)
                });
                e.register(COPY_SYSTEMS, |e, a| {
                    let data = e.mem.u32(a[0] + 4);
                    let size = e.mem.u32(a[0] + 8);
                    e.mem.set_u32(a[1] + 4, data);
                    e.mem.set_u32(a[1] + 8, size);
                    Ret::default()
                });
                e.register(DESTROY_SYSTEM, nothing);
                e.register(MEMORY_DEALLOCATE, nothing);
                e.register(NO_OP, nothing);
                e.register(GET_TIMER, |_, _| Ret {
                    eax: 100,
                    edx: 1,
                    ..Ret::default()
                });
                e.register(FLOAT_TO_INT64, |_, _| Ret {
                    eax: 0x55,
                    edx: 0x66,
                    ..Ret::default()
                });
                e.register(HEAP_ALLOCATE, |e, a| {
                    let block = e.mem.alloc(a[0]);
                    ret(block)
                });
                e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
                    let block = e.mem.alloc(a[1]);
                    ret(block)
                });

                roots(e, &[]);
                let this = util(e, &[]);
                args![this, 0x77u32+case.word(0), 3u32].to_vec()
            })
            .goes_by_address(&[0x00ca_0f00])
            .run()
            .assert_same();
    }
}
mod hkpackednitristripsshape_strip_transforms {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::hkpackednitristripsshape_strip_transforms;
    use engine_typed::havok::triangle_and_weapon_shapes::HkPackedNiTriStripsData;
    use engine_typed::havok::HAVOK;
    #[test]
    fn advance_strip_part() {
        Diff::new(entry!(
            0x00ca_35f5,
            hkpackednitristripsshape_strip_transforms::advance_strip_part(
                Ptr<HkPackedNiTriStripsData>,
                u32,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let data = e.mem.alloc(64);
            let parts = e.mem.alloc(48);
            let triangles = e.mem.alloc(32);
            e.mem.set_u32(data + 0x14, triangles);
            e.mem.set_u32(data + 0x24, parts);
            for i in 0..3 {
                e.mem.set_u32(parts + 4 + i * 12, 4);
            }
            e.mem.set_u16(triangles + 8, 12);
            args![data, 2u32 - case.word(0), 1u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_21_transform_strip_bounds_strip_transforms {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_transform_strip_bounds_strip_transforms;
    use engine_typed::havok::HAVOK;
    #[test]
    fn transform_strip_bounds() {
        Diff::new(entry!(
            0x00ca_4120,
            support_21_transform_strip_bounds_strip_transforms::transform_strip_bounds(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let shape = e.mem.alloc(0xb0);
            let matrix = e.mem.alloc(64);
            let entries = e.mem.alloc(8);
            let entry = e.mem.alloc(48);
            let vertices = e.mem.alloc(24);
            e.mem.set_u32(shape + 0xa0, 1);
            e.mem.set_u32(shape + 0x98, entries);
            e.mem.set_u32(entries, entry);
            e.mem.set_u32(entry + 32, vertices);
            e.mem.set_u16(entry + 8, 2);
            e.mem.set_f32(0x0126_82c8, 0.5);
            e.mem.set_f32(0x0104_da48, 1.0e20);
            e.mem.set_f32(0x0104_e148, -1.0e20);
            for i in 0..3 {
                e.mem.set_f32(matrix + i * 20, 1.0);
                e.mem.set_f32(shape + 0x80 + 4 * i, 2.0);
            }
            e.mem.set_f32(vertices, -3.0);
            e.mem.set_f32(vertices + 16, 4.0 + case.word(0) as f32);
            args![shape, matrix].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod weaponobject_strip_transforms {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::weaponobject_strip_transforms;
    #[test]
    fn weapon_object_init() {
        Diff::new(entry!(
            0x00c8_92c0,
            weaponobject_strip_transforms::weapon_object_init(u32, u32, u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x0062_bc90])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let object = e.mem.alloc(0x80);
            let collision = e.mem.alloc(64);
            let node = e.mem.alloc(80);
            let controller = e.mem.alloc(32);
            let table = e.mem.alloc(0xa0);
            e.mem.set_u32(collision + 8, node);
            e.mem.set_u32(controller, table);
            e.mem.set_u32(table + 0x98, 0x0300_0014);
            e.mem.set_u16(controller + 8, 16);
            e.register_double(0x00a5_c570, move |_, _| controller.into_ret());
            e.register_double(0x0065_3290, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c6_b980, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x0062_bc90, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c8_9050, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x0300_0014, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![object, 1u32, 2u32, 3u32, collision, 5u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00c6_b980, 0x00c8_9050])
        .goes_by_address(&[0x0065_3290, 0x00a5_c570])
        .run()
        .assert_same();
    }
}
mod support_21_constructs_a_character_controller_sweep {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::triangle_and_weapon_shapes::support_21_constructs_a_character_controller_sweep;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONTEXT_CONSTRUCT: u32 = 0x00ca_9580;

    const CONTROLLER_INIT: u32 = 0x00c7_3ed0;

    const DEGREES_TO_RADIANS: u32 = 0x0102_3128;

    const FLOAT_HEIGHT: u32 = 0x0101_7b78;

    const FLOAT_LOD_DISTANCE: u32 = 0x0101_2054;

    const FLOAT_ONE: u32 = 0x0101_2068;

    const FLOAT_RADIUS: u32 = 0x0101_62c0;

    const FLOAT_ZERO: u32 = 0x0101_1d78;

    const LISTENER_CONSTRUCT: u32 = 0x00c6_c7a0;

    const MAX_TILT_DEGREES: u32 = 0x011b_0148;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PROXY_CONSTRUCT: u32 = 0x00c6_ce80;

    const SCOPE_WORD: u32 = 0x2b4;

    const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;

    const ALLOCATOR_TABLE: u32 = 0x0120_8000;

    type Lanes = Rc<RefCell<Vec<f32>>>;

    const SLOT_ALLOCATE: u32 = 0x7000_000c;

    #[test]
    fn constructs_a_character_controller() {
        Diff::new(entry!(0x00c7_41e0, support_21_constructs_a_character_controller_sweep::constructs_a_character_controller(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let (granted, _capacity) = [(0xe0u32, 2u32), (0x30, 0x8000_0000)][0];

            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            e.mem.set_f32(FLOAT_RADIUS, 2.0);
            e.mem.set_f32(FLOAT_HEIGHT, 10.0);
            e.mem.set_f32(FLOAT_LOD_DISTANCE, -1.0);
            e.mem.set_f32(MAX_TILT_DEGREES, 47.0);
            e.mem
                .set_f64(DEGREES_TO_RADIANS, std::f64::consts::PI / 180.0);

            let this = Ptr::<()>::new(e.mem.alloc(0x650));
            let info = e.mem.alloc(0xb0);
            e.mem.set_u32(info + 0x9c, 0x1111);
            e.mem.set_u32(info + 0xa4, 0x2222);
            e.mem.set_f32(info + 0xa8, 4.0);
            e.mem.set_f32(info + 0xac, 0.375);


            let router = e.mem.alloc(0x20);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(router + 0x10, allocator);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, SLOT_ALLOCATE]);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let block = e.mem.alloc(0x230);
            e.register_double(SLOT_ALLOCATE, move |e, a| {

                e.mem.set_u32(a[1], granted);
                block.into_ret()
            });
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            e.register(PROXY_CONSTRUCT, |_, _| Ret::default());
            e.register(CONTEXT_CONSTRUCT, |_, _| Ret::default());
            e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, _| Ret::default());
            let lanes: Lanes = Rc::default();
            let seen = lanes.clone();
            e.register_double(LISTENER_CONSTRUCT, move |e, a| {
                for lane in 0..4 {
                    seen.borrow_mut().push(e.mem.f32(a[1] + 4 * lane));
                }
                Ret::default()
            });
            let scope = e.tls() + SCOPE_WORD;
            e.mem.set_u32(scope, 0x77+case.word(0));
            let during = Rc::new(Cell::new(0u32));
            let seen_scope = during.clone();
            e.register_double(CONTROLLER_INIT, move |e, _| {
                seen_scope.set(e.mem.u32(scope));
                Ret::default()
            });
args![this, Ptr::<()>::new(info)].to_vec()
}).goes_by_address(&[0x00c6_ce80, 0x00ca_9580, 0x00c6_c7a0])
.goes_by_address(&[0x00c7_3ed0])
.run().assert_same();
    }
}
