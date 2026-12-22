//! Differential fixtures for Havok plane and tri-strips shapes, collision objects, phantoms and constraint actions.
use engine as _;
mod bhkorienthingedbodyaction_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shapes_objects_and_actions::bhkorienthingedbodyaction_dispatch;
    use engine_typed::havok::shapes_objects_and_actions::BhkOrientHingedBodyAction;
    use engine_typed::havok::HAVOK;
    const ACTION_COUNT: u32 = 0x0126_8118;

    const DEFAULT_FLOAT_30: u32 = 0x0101_6248;

    const DEFAULT_FLOAT_34: u32 = 0x0101_e2bc;

    const DEFAULT_VECTOR: u32 = 0x0126_7e30;

    const OBJECT_COUNT: u32 = 0x0126_83e8;

    const SERIALIZABLE_COUNT: u32 = 0x0126_8154;

    const BASE_COPY_CINFO: u32 = 0x00c8_67d0;

    fn action_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkOrientHingedBodyAction> {
        Ptr::new(object_with_slots(e, 0x10, slots))
    }

    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        let raw = e.mem.alloc(size + 0x10);
        (raw + 0xf) & !0xf
    }

    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn copies_the_vectors_and_the_quieted_floats() {
        Diff::new(entry!(
            0x00cb_84a0,
            bhkorienthingedbodyaction_dispatch::copies_the_vectors_and_the_quieted_floats(
                Ptr<BhkOrientHingedBodyAction>,
                Ptr,
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(ACTION_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(DEFAULT_FLOAT_30, 4);
            e.map(DEFAULT_FLOAT_34, 4);

            e.register(BASE_COPY_CINFO, |_, _| Ret::default());
            let havok = aligned_block(e, 0x60);
            for word in 0..4 {
                e.mem.set_u32(havok + 0x20 + 4 * word, 0x100 + word);
                e.mem.set_u32(havok + 0x30 + 4 * word, 0x200 + word);
            }
            e.mem.set_u32(havok + 0x50, 0x7f80_0001);
            e.mem.set_f32(havok + 0x54, 2.5);
            let this = action_with_slots(e, &[]);
            e.set(this, BhkOrientHingedBodyAction::phkObject, Ptr::new(havok));
            let cinfo = aligned_block(e, 0x50);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhknitristripsshape_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_resources::BhkNiTriStripsShape;
    use engine_typed::havok::shapes_objects_and_actions::bhknitristripsshape_group;
    use engine_typed::havok::HAVOK;
    const CINFO_FLOAT: u32 = 0x010c_72c0;

    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    const LOGGER: u32 = 0x0126_8360;

    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;

    const SHAPE_COUNT: u32 = 0x0126_86d0;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkNiTriStripsShape> {
        Ptr::new(object_with_slots(e, 0x14, slots))
    }

    fn stream_fixture(e: &mut Engine, version: u32, read: u32, write: u32) -> (u32, u32) {
        let stream = object_with_slots(e, 0x260, &[(0x30, 0x7000_0030)]);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 4, version);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, read);
        e.mem.set_u32(io + 0xc, write);
        (stream, io)
    }

    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn bhk_ni_tri_strips_shape_load_c_info() {
        Diff::new(entry!(
            0x00ca_6780,
            bhknitristripsshape_group::bhk_ni_tri_strips_shape_load_c_info(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (version, native, _size, _swapped) = [
                (3, 0u8, 0x30u32, false),
                (4, 1, 0x40, false),
                (4, 0, 0x40, true),
                (7, 0, 0x40, true),
            ][0];

            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let cinfo = e.mem.alloc(0x40);
            let offset = [0x20, 0x24, 0x28, 0x2c][0];
            e.mem.set_u32(cinfo + offset, 0x1122_3344);

            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            e.register(0x7000_00a8, |_, _| ret(0x40));
            e.register(0x7000_0008, |_, _| ret(0x2c));
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4), (0xa8, 0x7000_00a8)]);
            let (stream, _io) = stream_fixture(e, version, 0x7000_0008, 0);
            e.mem.set_u8(stream + 0x1e5, native);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkorienthingedbodyaction_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shapes_objects_and_actions::bhkorienthingedbodyaction_group;
    use engine_typed::havok::shapes_objects_and_actions::BhkOrientHingedBodyAction;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ACTION_COUNT: u32 = 0x0126_8118;

    const BASE_LOAD_BINARY: u32 = 0x00c8_6790;

    const DEFAULT_FLOAT_30: u32 = 0x0101_6248;

    const DEFAULT_FLOAT_34: u32 = 0x0101_e2bc;

    const DEFAULT_VECTOR: u32 = 0x0126_7e30;

    const OBJECT_COUNT: u32 = 0x0126_83e8;

    const SERIALIZABLE_COUNT: u32 = 0x0126_8154;

    fn action_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkOrientHingedBodyAction> {
        Ptr::new(object_with_slots(e, 0x10, slots))
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    const BASE_SAVE_BINARY: u32 = 0x00c8_68b0;

    #[test]
    fn bhk_orient_hinged_body_action_load_binary() {
        Diff::new(entry!(
            0x00cb_8590,
            bhkorienthingedbodyaction_group::bhk_orient_hinged_body_action_load_binary(
                Ptr<BhkOrientHingedBodyAction>,
                Ptr,
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (flag, _swapped) = [(0u8, true), (1, false), (2, true)][0];
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(ACTION_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(DEFAULT_FLOAT_30, 4);
            e.map(DEFAULT_FLOAT_34, 4);

            e.register(BASE_LOAD_BINARY, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x50);
            let word = 0u32;
            e.mem.set_u32(cinfo + 0x10 + 4 * word, 0x0102_0300 + word);

            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let this = action_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u8(stream + 0x1e5, flag);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_orient_hinged_body_action_save_binary() {
        Diff::new(entry!(
            0x00cb_8610,
            bhkorienthingedbodyaction_group::bhk_orient_hinged_body_action_save_binary(
                Ptr<BhkOrientHingedBodyAction>,
                Ptr,
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (flag, _swapped) = [(0u8, true), (1, false)][0];
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(ACTION_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(DEFAULT_FLOAT_30, 4);
            e.map(DEFAULT_FLOAT_34, 4);

            let cinfo = e.mem.alloc(0x50);
            let word = 0u32;
            e.mem.set_u32(cinfo + 0x10 + 4 * word, 0x0a0b_0c00 + word);

            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let seen = Rc::new(RefCell::new(Vec::new()));
            let during = seen.clone();
            e.register_double(BASE_SAVE_BINARY, move |e, _| {
                *during.borrow_mut() = (0..10).map(|w| e.mem.u32(cinfo + 0x10 + 4 * w)).collect();
                Ret::default()
            });
            let this = action_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u8(stream + 0x1e4, flag);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkplaneshape_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shapes_objects_and_actions::bhkplaneshape_group;
    use engine_typed::havok::shapes_objects_and_actions::BhkPlaneShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_RTTI: u32 = 0x0126_8670;

    const OBJECT_COUNT: u32 = 0x0126_866c;

    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;

    const SHAPE_COUNT: u32 = 0x0126_8f8c;

    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;

    const VECTOR_ASSIGN: u32 = 0x004b_4db0;

    fn shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkPlaneShape> {
        Ptr::new(object_with_slots(e, 0x14, slots))
    }

    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;

    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;

    const HAVOK_PLANE_CONSTRUCT: u32 = 0x00d5_5240;

    const HAVOK_RELEASE: u32 = 0x00c9_05b0;

    const ALLOCATOR_ROUTER: u32 = 0x00c8_5750;

    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    const BASE_GET_VIEWER_STRINGS: u32 = 0x00d5_4ed0;

    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

    const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

    const SCALE_VECTOR: u32 = 0x0045_8620;

    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        let raw = e.mem.alloc(size + 0x10);
        (raw + 0xf) & !0xf
    }

    fn install_viewer_doubles(e: &mut Engine) -> Rc<RefCell<Vec<u32>>> {
        e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
        e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
        e.register(NI_POINT3_GET_VIEWER_STRING, |_, _| ret(0xb000));
        e.register(NI_GET_VIEWER_STRING_FLOAT, |_, _| ret(0xc000));
        e.register(STRINGS_GROW, |_, _| Ret::default());
        let stored = Rc::new(RefCell::new(Vec::new()));
        let sink = stored.clone();
        e.register_double(STRINGS_SET_AT, move |e, a| {
            sink.borrow_mut().push(e.mem.u32(a[2]));
            Ret::default()
        });
        stored
    }

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    #[test]
    fn bhk_plane_shape_load_binary() {
        Diff::new(entry!(
            0x00cc_b350,
            bhkplaneshape_group::bhk_plane_shape_load_binary(Ptr<BhkPlaneShape>, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (flag, _swapped) = [(0u8, true), (1, false), (2, true)][0];
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            e.register(SHAPE_LOAD_BINARY, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x50);
            let word = 0u32;
            e.mem.set_u32(cinfo + 0x10 + 4 * word, 0x0102_0300 + word);

            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u8(stream + 0x1e5, flag);
            args![this, stream].to_vec()
        })
        .goes_by_address(&[0x00c8_4d00])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_plane_shape_save_binary() {
        Diff::new(entry!(
            0x00cc_b3e0,
            bhkplaneshape_group::bhk_plane_shape_save_binary(Ptr<BhkPlaneShape>, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (flag, _swapped) = [(0u8, true), (1, false)][0];
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            let cinfo = e.mem.alloc(0x50);
            let word = 0u32;
            e.mem.set_u32(cinfo + 0x10 + 4 * word, 0x0a0b_0c00 + word);

            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let seen = Rc::new(RefCell::new(Vec::new()));
            let during = seen.clone();
            e.register_double(SHAPE_SAVE_BINARY, move |e, _| {
                *during.borrow_mut() = (0..12)
                    .map(|word| e.mem.u32(cinfo + 0x10 + 4 * word))
                    .collect();
                Ret::default()
            });
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u8(stream + 0x1e4, flag);
            args![this, stream].to_vec()
        })
        .goes_by_address(&[0x00c8_4d50])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_plane_shape_init() {
        Diff::new(entry!(
            0x00cc_b5d0,
            bhkplaneshape_group::bhk_plane_shape_init(Ptr<BhkPlaneShape>, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d5_5240])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            let allocator = object_with_slots(e, 0x10, &[(4, 0x7000_0004)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(ALLOCATOR_ROUTER, move |_, _| ret(router));
            let block = e.mem.alloc(0x40);
            e.register_double(0x7000_0004, move |_, _| ret(block));
            let made = e.mem.alloc(0x10);
            let vectors = Rc::new(RefCell::new(Vec::new()));
            let seen = vectors.clone();
            e.register_double(HAVOK_PLANE_CONSTRUCT, move |e, a| {
                assert_eq!(a[1] & 0xf, 0);
                *seen.borrow_mut() = [a[1], a[2], a[3]]
                    .iter()
                    .map(|vector| (0..4).map(|lane| e.mem.u32(vector + 4 * lane)).collect())
                    .collect::<Vec<Vec<u32>>>();
                ret(made)
            });
            e.register(HAVOK_RELEASE, |_, _| Ret::default());
            e.register(0x7000_008c, |_, _| Ret::default());
            e.register(0x7000_00bc, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x50);
            for word in 0..12 {
                e.mem.set_u32(cinfo + 0x10 + 4 * word, 0x100 + word);
            }
            let this = shape_with_slots(e, &[(0x8c, 0x7000_008c), (0xbc, 0x7000_00bc)]);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_plane_shape_create_cinfo() {
        Diff::new(entry!(
            0x00cc_b730,
            bhkplaneshape_group::bhk_plane_shape_create_cinfo(Ptr<BhkPlaneShape>, Ptr) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            e.register(SHAPE_COPY_CINFO, |_, _| Ret::default());
            e.register(VECTOR_ASSIGN, |_, _| Ret::default());

            let raw = e.mem.alloc(0x80) + 0x9;
            let raw = raw - (raw & 0xf) + 9;
            e.register_double(MEMORY_MANAGER_ALLOCATE, move |e, _| {
                for offset in 0..0x50 {
                    e.mem.set_u8(raw + 7 + offset, 0xaa);
                }
                ret(raw)
            });
            let this = shape_with_slots(e, &[]);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            let created = e.mem.alloc(4);
            args![this, created].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_plane_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_b810,
            bhkplaneshape_group::bhk_plane_shape_get_viewer_strings(Ptr<BhkPlaneShape>, Ptr)
        ))
        .goes_by_address(&[0x0045_8620, 0x0096_ae90, 0x00a7_d330, 0x00d5_4ed0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            let _stored = install_viewer_doubles(e);
            let converted = Rc::new(RefCell::new(Vec::new()));
            let seen = converted.clone();
            e.register_double(SCALE_VECTOR, move |e, a| {
                assert_eq!(a[1] & 0xf, 0);
                *seen.borrow_mut() = (0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)).collect();
                for lane in 0..3 {
                    e.mem.set_f32(a[0] + 4 * lane, 7.0 + lane as f32);
                }
                ret(a[0])
            });
            let havok = aligned_block(e, 0x40);
            for (lane, bits) in [0x1111u32, 0x2222, 0x3333, 0x7f80_0001].iter().enumerate() {
                e.mem.set_u32(havok + 0x10 + 4 * lane as u32, *bits);
            }
            let this = shape_with_slots(e, &[]);
            e.set(this, BhkPlaneShape::phkObject, Ptr::new(havok));
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 20);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkphantom_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shapes_objects_and_actions::bhkphantom_object;
    use engine_typed::havok::shapes_objects_and_actions::BhkPhantom;
    use engine_typed::havok::HAVOK;
    const STRINGS_GROW: u32 = 0x0096_ad30;

    const PHANTOM_RTTI: u32 = 0x0126_823c;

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

    pub(crate) const WORLD_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00c8_6190;

    #[test]
    fn bhk_phantom_get_viewer_strings() {
        Diff::new(entry!(
            0x00c9_f480,
            bhkphantom_object::bhk_phantom_get_viewer_strings(Ptr<BhkPhantom>, u32)
        ))
        .goes_by_address(&[0x0096_ae90, 0x00a7_d330])
        .family_with_doubles(&HAVOK)
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            viewer_doubles(e);
            e.register(WORLD_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.map(PHANTOM_RTTI, 4);
            e.mem.set_u32(PHANTOM_RTTI, 0x300);
            let this = e.mem.alloc(0x18);
            let strings = strings_header(e, 1, 4, 2);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 9);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkpointtopathconstraint_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shapes_objects_and_actions::bhkpointtopathconstraint_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;

    const DATA_CONSTRUCT: u32 = 0x00cb_9090;

    const DATA_SIZE: u32 = 0xe0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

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

    fn source_data(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(DATA_SIZE);
        for word in 0..(DATA_SIZE / 4) {
            e.mem.set_f32(data + word * 4, 1.0 + word as f32);
        }

        e.mem.set_u32(data + 0x1c, 0x7fa0_0000);
        e.mem.set_u8(data + 0x20, 0x5a);
        data
    }

    #[test]
    fn hk_point_to_path_constraint_cinfo_clone_data() {
        Diff::new(entry!(
            0x00d8_6300,
            bhkpointtopathconstraint_object::hk_point_to_path_constraint_cinfo_clone_data(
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
            record(e, CINFO_CLONE_DATA, 0, &log);
            record(e, DATA_CONSTRUCT, 0, &log);
            args![cinfo, target, info].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkpositionconstraintmotor_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shapes_objects_and_actions::bhkpositionconstraintmotor_object;
    use engine_typed::havok::shapes_objects_and_actions::BhkPositionConstraintMotor;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_RTTI: u32 = 0x0126_8730;

    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    #[test]
    fn bhk_position_constraint_motor_get_viewer_strings() {
        Diff::new(entry!(
            0x00cf_4300,
            bhkpositionconstraintmotor_object::bhk_position_constraint_motor_get_viewer_strings(
                Ptr<BhkPositionConstraintMotor>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x0096_ae90, 0x00a7_d330])
        .family(&HAVOK)
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(CLASS_RTTI, 4);
            e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
            e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
            e.register(STRINGS_GROW, |_, _| Ret::default());
            let stored = Rc::new(RefCell::new(Vec::new()));
            let sink = stored.clone();
            e.register_double(STRINGS_SET_AT, move |e, a| {
                sink.borrow_mut().push((a[1], e.mem.u32(a[2])));
                Ret::default()
            });
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 2);
            e.mem.set_u16(strings + 0xa, 2);
            e.mem.set_u16(strings + 0xe, 6);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![0x5000u32, strings].to_vec()
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhknitristripsshape_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_resources::BhkNiTriStripsShape;
    use engine_typed::havok::shapes_objects_and_actions::bhknitristripsshape_record;
    use engine_typed::havok::HAVOK;
    const CINFO_FLOAT: u32 = 0x010c_72c0;

    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    const LOGGER: u32 = 0x0126_8360;

    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;

    const SHAPE_COUNT: u32 = 0x0126_86d0;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn shape(e: &mut Engine) -> Ptr<BhkNiTriStripsShape> {
        e.new_object::<BhkNiTriStripsShape>()
    }

    #[test]
    fn bhk_ni_tri_strips_shape_q_sub_material() {
        Diff::new(entry!(
            0x00ca_68d0,
            bhknitristripsshape_record::bhk_ni_tri_strips_shape_q_sub_material(
                Ptr<BhkNiTriStripsShape>,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[
            0xffff_ffff,
            0x0010_0005,
            0x0020_0000,
        ])])
        .setup(|e, case| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let this = shape(e);
            e.set(this, BhkNiTriStripsShape::eMaterial, 0x25);
            let havok = e.mem.alloc(0xa0);
            let table = e.mem.alloc(0x18);
            let data = e.mem.alloc(0x20);
            e.mem.set_u16(data + 0xc, (0x13 << 6) | 0x20);
            e.mem.set_u32(table + 8, data);
            e.mem.set_u32(havok + 0x98, table);
            e.mem.set_u32(this.addr() + 8, havok);
            args![this, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkorienthingedbodyaction_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shapes_objects_and_actions::bhkorienthingedbodyaction_record;
    use engine_typed::havok::shapes_objects_and_actions::BhkOrientHingedBodyAction;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ACTION_COUNT: u32 = 0x0126_8118;

    const DEFAULT_FLOAT_30: u32 = 0x0101_6248;

    const DEFAULT_FLOAT_34: u32 = 0x0101_e2bc;

    const DEFAULT_VECTOR: u32 = 0x0126_7e30;

    const OBJECT_COUNT: u32 = 0x0126_83e8;

    const SERIALIZABLE_COUNT: u32 = 0x0126_8154;

    fn action_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkOrientHingedBodyAction> {
        Ptr::new(object_with_slots(e, 0x10, slots))
    }

    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const BASE_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;

    const CLASS_RTTI: u32 = 0x0126_83ec;

    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    #[test]
    fn bhk_orient_hinged_body_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00cb_89c0,
            bhkorienthingedbodyaction_record::bhk_orient_hinged_body_action_get_viewer_strings(
                Ptr<BhkOrientHingedBodyAction>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x0096_ae90, 0x00a7_d330])
        .family_with_doubles(&HAVOK)
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(ACTION_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(DEFAULT_FLOAT_30, 4);
            e.map(DEFAULT_FLOAT_34, 4);

            e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
            e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
            e.register(STRINGS_GROW, |_, _| Ret::default());
            let stored = Rc::new(RefCell::new(Vec::new()));
            let seen = stored.clone();
            e.register_double(STRINGS_SET_AT, move |e, a| {
                seen.borrow_mut().push((a[1], e.mem.u32(a[2])));
                Ret::default()
            });
            let this = action_with_slots(e, &[]);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 4);
            e.mem.set_u16(strings + 0xa, 2);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkpcollisionobject_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_resources::BhkNiCollisionObject;
    use engine_typed::havok::shapes_objects_and_actions::bhkpcollisionobject_record;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_FACTOR: u32 = 0x0101_2054;

    const CLASS_RTTI: u32 = 0x0126_8168;

    const HALF: u32 = 0x0101_6248;

    const HAVOK_SCALE: u32 = 0x0126_8170;

    const LOCK: u32 = 0x0126_7b80;

    fn collision_object(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkNiCollisionObject> {
        Ptr::new(object_with_slots(e, 0x14, slots))
    }

    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    const REFRESH_LOCAL_TRANSFORM: u32 = 0x00a6_8bf0;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const BASE_ADD_VIEWER_STRINGS: u32 = 0x00c6_c430;

    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    #[test]
    fn bhk_p_collision_object_hk_to_ni_transform() {
        Diff::new(entry!(
            0x00c8_8020,
            bhkpcollisionobject_record::bhk_p_collision_object_hk_to_ni_transform(
                Ptr<BhkNiCollisionObject>,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HALF, 4);
            e.map(HAVOK_SCALE, 4);
            e.map(BOX_FACTOR, 4);
            e.map(LOCK, 8);
            e.map(CLASS_RTTI, 4);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(HAVOK_SCALE, 0.25);
            e.mem.set_f32(BOX_FACTOR, -1.0);

            e.register(0x7000_00b8, |_, _| Ret::default());
            let this = collision_object(e, &[(0xb8, 0x7000_00b8)]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_p_collision_object_ni_to_hk_transform() {
        Diff::new(entry!(
            0x00c8_80f0,
            bhkpcollisionobject_record::bhk_p_collision_object_ni_to_hk_transform(
                Ptr<BhkNiCollisionObject>,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HALF, 4);
            e.map(HAVOK_SCALE, 4);
            e.map(BOX_FACTOR, 4);
            e.map(LOCK, 8);
            e.map(CLASS_RTTI, 4);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(HAVOK_SCALE, 0.25);
            e.mem.set_f32(BOX_FACTOR, -1.0);

            e.register(REFRESH_LOCAL_TRANSFORM, |_, _| Ret::default());
            let this = collision_object(e, &[]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_p_collision_object_add_viewer_strings() {
        Diff::new(entry!(
            0x00c8_82c0,
            bhkpcollisionobject_record::bhk_p_collision_object_add_viewer_strings(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c6_c430, 0x0096_ae90, 0x00a7_d330])
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HALF, 4);
            e.map(HAVOK_SCALE, 4);
            e.map(BOX_FACTOR, 4);
            e.map(LOCK, 8);
            e.map(CLASS_RTTI, 4);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(HAVOK_SCALE, 0.25);
            e.mem.set_f32(BOX_FACTOR, -1.0);

            e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
            e.register(BASE_ADD_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
            e.register(STRINGS_GROW, |_, _| Ret::default());
            let stored = Rc::new(RefCell::new(Vec::new()));
            let sink = stored.clone();
            e.register_double(STRINGS_SET_AT, move |e, a| {
                sink.borrow_mut().push((a[1], e.mem.u32(a[2])));
                Ret::default()
            });
            let this = collision_object(e, &[]);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 4);
            e.mem.set_u16(strings + 0xa, 1);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkorienthingedbodyaction_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shapes_objects_and_actions::bhkorienthingedbodyaction_service;
    use engine_typed::havok::shapes_objects_and_actions::BhkOrientHingedBodyAction;
    use engine_typed::havok::HAVOK;
    const ACTION_COUNT: u32 = 0x0126_8118;

    const DEFAULT_FLOAT_30: u32 = 0x0101_6248;

    const DEFAULT_FLOAT_34: u32 = 0x0101_e2bc;

    const DEFAULT_VECTOR: u32 = 0x0126_7e30;

    const OBJECT_COUNT: u32 = 0x0126_83e8;

    const SERIALIZABLE_COUNT: u32 = 0x0126_8154;

    fn action_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkOrientHingedBodyAction> {
        Ptr::new(object_with_slots(e, 0x10, slots))
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    const BASE_COPY_CINFO: u32 = 0x00c8_67d0;

    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        let raw = e.mem.alloc(size + 0x10);
        (raw + 0xf) & !0xf
    }

    #[test]
    fn bhk_orient_hinged_body_action_create_cinfo() {
        Diff::new(entry!(
            0x00cb_87e0,
            bhkorienthingedbodyaction_service::bhk_orient_hinged_body_action_create_cinfo(
                Ptr<BhkOrientHingedBodyAction>,
                Ptr,
            )
                -> Ptr
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(ACTION_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(DEFAULT_FLOAT_30, 4);
            e.map(DEFAULT_FLOAT_34, 4);

            e.register(BASE_COPY_CINFO, |_, _| Ret::default());

            for word in 0..4 {
                e.mem.set_u32(DEFAULT_VECTOR + 4 * word, 0x300 + word);
            }
            e.mem.set_u32(DEFAULT_FLOAT_30, 0x7f80_0001);
            e.mem.set_f32(DEFAULT_FLOAT_34, 0.75);

            let raw = e.mem.alloc(0x80) + 0x9;
            let raw = raw - (raw & 0xf) + 9;
            e.register_double(MEMORY_MANAGER_ALLOCATE, move |_, _| ret(raw));
            let havok = aligned_block(e, 0x60);
            for word in 0..4 {
                e.mem.set_u32(havok + 0x20 + 4 * word, 0x500 + word);
                e.mem.set_u32(havok + 0x30 + 4 * word, 0x600 + word);
            }
            e.mem.set_f32(havok + 0x50, 1.5);
            e.mem.set_f32(havok + 0x54, 3.5);
            let this = action_with_slots(e, &[]);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            let created = e.mem.alloc(4);
            args![this, created].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkpositionconstraintmotor_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shapes_objects_and_actions::bhkpositionconstraintmotor_state;
    use engine_typed::havok::shapes_objects_and_actions::BhkPositionConstraintMotor;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_READ: u32 = 0x00d8_6100;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn stream_fixture(e: &mut Engine, read: u32, write: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x260);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, read);
        e.mem.set_u32(io + 0xc, write);
        (stream, io)
    }

    const BASE_WRITE: u32 = 0x00d8_6160;

    #[test]
    fn the_reader_reads_the_four_words_through_the_input_object() {
        Diff::new(entry!(0x00cf_41c0, bhkpositionconstraintmotor_state::the_reader_reads_the_four_words_through_the_input_object(Ptr<BhkPositionConstraintMotor>, Ptr)))

            .goes_by_address(&[0x00d8_6100]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(BASE_READ, |_, _| Ret::default());

                let counter = Rc::new(RefCell::new(0u32));
                let calls = counter.clone();
                e.register_double(0x7000_0008, move |e, a| {
                    let mut count = calls.borrow_mut();
                    *count += 1;

                    assert_eq!(e.mem.u32(a[3]), 4);
                    e.mem.set_u32(a[1], 0x1000 + *count);
                    ret(4)
                });
                let (stream, _io) = stream_fixture(e, 0x7000_0008, 0x7000_000c);
                let this = e.new_object::<BhkPositionConstraintMotor>();
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_writer_writes_the_four_words_through_the_output_object() {
        Diff::new(entry!(0x00cf_4260, bhkpositionconstraintmotor_state::the_writer_writes_the_four_words_through_the_output_object(Ptr<BhkPositionConstraintMotor>, Ptr)))

            .goes_by_address(&[0x00d8_6160]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(BASE_WRITE, |_, _| Ret::default());
                let written = Rc::new(RefCell::new(Vec::new()));
                let sink = written.clone();
                e.register_double(0x7000_000c, move |e, a| {
                    assert_eq!(e.mem.u32(a[3]), 4);
                    sink.borrow_mut().push(e.mem.u32(a[1]));

                    ret(if sink.borrow().len() == 3 { 2 } else { 4 })
                });
                let (stream, _io) = stream_fixture(e, 0x7000_0008, 0x7000_000c);
                let this = e.new_object::<BhkPositionConstraintMotor>();
                e.set(this, BhkPositionConstraintMotor::firstWord, 11);
                e.set(this, BhkPositionConstraintMotor::secondWord, 22);
                e.set(this, BhkPositionConstraintMotor::thirdWord, 33);
                e.set(this, BhkPositionConstraintMotor::fourthWord, 44);
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkpcollisionobject_streaming {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_resources::BhkNiCollisionObject;
    use engine_typed::havok::shapes_objects_and_actions::bhkpcollisionobject_streaming;
    #[test]
    fn bhk_p_collision_object_load_binary() {
        Diff::new(entry!(
            0x00c8_7f60,
            bhkpcollisionobject_streaming::bhk_p_collision_object_load_binary(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0x14, 0x15, 0x16])])
        .setup(|e, case| {
            let this = e.mem.alloc(32);
            let stream = e.mem.alloc(16);
            e.mem.set_u32(stream + 4, case.word(0));
            e.register_double(0x00a8_0fd0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c6_c330, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_p_collision_object_link_object() {
        Diff::new(entry!(
            0x00c8_7f80,
            bhkpcollisionobject_streaming::bhk_p_collision_object_link_object(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0x14, 0x15, 0x16])])
        .setup(|e, case| {
            let this = e.mem.alloc(32);
            let stream = e.mem.alloc(16);
            e.mem.set_u32(stream + 4, case.word(0));
            e.register_double(0x00a8_0ff0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c6_bb70, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkposearray_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shapes_objects_and_actions::bhkposearray_vector;
    const LOAD_FIXED_STRING: u32 = 0x00a6_4df0;

    const LOAD_TRANSFORM: u32 = 0x00cf_0b00;

    const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;

    const POOL_ALLOCATE: u32 = 0x00aa_3e40;

    const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;

    fn quiet_callees(e: &mut Engine) {
        e.register(NI_OBJECT_LOAD_BINARY, |_, _| Ret::default());
        e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, _| Ret::default());
        e.register(LOAD_FIXED_STRING, |_, _| Ret::default());
        e.register(LOAD_TRANSFORM, |_, _| Ret::default());
    }

    fn stream_with(e: &mut Engine, words: &[u32]) -> u32 {
        let stream = e.mem.alloc(0x300);
        let reader = e.mem.alloc(0x200);
        e.mem.set_u32(stream + 0x24c, reader);
        e.mem.set_u32(reader + 8, 0x0900_0001);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(reader + 0x20 + 4 * i as u32, *word);
        }
        e.register(0x0900_0001, |e, a| {
            let next = e.mem.u32(a[0] + 0x10);
            let word = e.mem.u32(a[0] + 0x20 + 4 * next);
            e.mem.set_u32(a[1], word);
            e.mem.set_u32(a[0] + 0x10, next + 1);
            Ret {
                eax: 4,
                ..Ret::default()
            }
        });
        stream
    }

    #[test]
    fn bhk_pose_array_load_binary() {
        Diff::new(entry!(
            0x00cc_1730,
            bhkposearray_vector::bhk_pose_array_load_binary(Ptr, u32)
        ))
        .goes_by_address(&[0x00a5_d610])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x55);
            let stream = stream_with(e, &[0, 0]);
            let this = e.mem.alloc(0x20);
            quiet_callees(e);
            e.register(POOL_ALLOCATE, |_, _| panic!("no allocation expected"));
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
