//! Differential fixtures for Havok path and plane constraints.
use engine as _;
mod hkppointtopathconstraintdata_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppointtopathconstraintdata_callback;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    struct Setup {
        tangent: [f32; 3],
        orientation: i8,
        friction: f32,
        closed: bool,
    }

    const ANGULAR_BILATERAL_JACOBIAN: u32 = 0x00dc_ee80;

    const HEADER_RECORD: u32 = 0x00d6_f2b0;

    const LINEAR_BILATERAL_JACOBIAN: u32 = 0x00dc_f280;

    const LINEAR_FRICTION_JACOBIAN: u32 = 0x00dc_f100;

    const LINEAR_LIMIT_JACOBIAN: u32 = 0x00dc_fa30;

    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;

    const VECTOR_SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const VECTOR_SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const VECTOR_SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const SLOT_10: u32 = 0x0900_0510;

    const SLOT_14: u32 = 0x0900_0514;

    const SLOT_18: u32 = 0x0900_0518;

    const SLOT_1C: u32 = 0x0900_051c;

    const SLOT_20: u32 = 0x0900_0520;

    const SLOT_24: u32 = 0x0900_0524;

    const SLOT_28: u32 = 0x0900_0528;

    type Seen = Rc<RefCell<Vec<(u32, Vec<f32>)>>>;

    fn data_object(e: &mut Engine) -> u32 {
        e.mem.alloc(0xb0)
    }

    fn path_object(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, double) in [
            (0x10, SLOT_10),
            (0x14, SLOT_14),
            (0x18, SLOT_18),
            (0x1c, SLOT_1C),
            (0x20, SLOT_20),
            (0x24, SLOT_24),
            (0x28, SLOT_28),
        ] {
            e.mem.set_u32(vtable + slot, double);
        }
        let path = e.mem.alloc(0x40);
        e.mem.set_u32(path, vtable);
        path
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    #[test]
    fn point_to_path_build_jacobian() {
        Diff::new(entry!(
            0x00de_ea90,
            hkppointtopathconstraintdata_callback::point_to_path_build_jacobian(Ptr, u32, u32)
        ))
        .goes_by_address(&[
            0x00cb_2240,
            0x00c7_f690,
            0x00c7_f640,
            0x00c7_f700,
            0x00dc_f280,
            0x00dc_ee80,
            0x00dc_fa30,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let setup: Setup = Setup {
                tangent: [1.0, 0.0, 0.0],
                orientation: 3,
                friction: 0.75,
                closed: false,
            };
            for page in [0x0101_1000, 0x0101_7000, 0x0101_6000, 0x010c_4000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }

            e.register(HEADER_RECORD, |_, _| Ret::default());
            e.register(TRANSFORM_SET_MUL, |e, a| {
                store_vec(e, a[0], [11.0, 0.0, 0.0, 0.0]);
                store_vec(e, a[0] + 0x10, [0.0, 12.0, 0.0, 0.0]);
                store_vec(e, a[0] + 0x20, [0.0, 0.0, 13.0, 0.0]);
                store_vec(e, a[0] + 0x30, [7.0, 8.0, 9.0, 0.0]);
                Ret::default()
            });
            e.register(VECTOR_SET_TRANSFORMED_INVERSE_POS, |_, _| Ret::default());
            e.register(VECTOR_SET_TRANSFORMED_POS, |e, a| {
                store_vec(e, a[0], [3.0, 3.0, 3.0, 0.0]);
                Ret::default()
            });
            let calls = Rc::new(Cell::new(0));
            let rotated = Rc::clone(&calls);
            let [x, y, z] = setup.tangent;
            e.register_double(VECTOR_SET_ROTATED_DIR, move |e, a| {
                let first = rotated.get() == 0;
                rotated.set(rotated.get() + 1);

                store_vec(
                    e,
                    a[0],
                    if first {
                        [x, y, z, 0.0]
                    } else {
                        [0.0, 0.0, 1.0, 0.0]
                    },
                );
                Ret::default()
            });
            e.register(SLOT_10, |_, _| Ret {
                st0: 0.5,
                ..Ret::default()
            });
            e.register(SLOT_14, |e, a| {
                store_vec(e, a[2], [0.25, 0.5, 0.75, 0.0]);
                Ret::default()
            });
            e.register(SLOT_18, |_, _| Ret {
                st0: 1.5,
                ..Ret::default()
            });
            e.register(SLOT_1C, |_, _| Ret {
                st0: 2.5,
                ..Ret::default()
            });
            let slot_20 = Rc::new(Cell::new(0));
            let counter = Rc::clone(&slot_20);
            e.register_double(SLOT_20, move |_, a| {
                counter.set(counter.get() + 1);

                let st0 = if counter.get() == 1 {
                    -2.0
                } else {
                    f64::from(f32::from_bits(a[1])) * 10.0
                };
                Ret {
                    st0,
                    ..Ret::default()
                }
            });
            e.register(SLOT_24, |e, a| {
                store_vec(e, a[2], [0.0, 1.0, 0.0, 0.0]);
                Ret::default()
            });
            let closed = setup.closed;
            e.register_double(SLOT_28, move |e, a| {
                e.mem.set_u8(a[1], u8::from(closed));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let seen: Seen = Rc::new(RefCell::new(Vec::new()));
            for (address, words) in [
                (LINEAR_FRICTION_JACOBIAN, 10),
                (LINEAR_BILATERAL_JACOBIAN, 12),
                (ANGULAR_BILATERAL_JACOBIAN, 12),
                (LINEAR_LIMIT_JACOBIAN, 14),
            ] {
                let log = Rc::clone(&seen);
                e.register_double(address, move |e, a| {
                    let block = (0..words).map(|i| e.mem.f32(a[0] + 4 * i)).collect();
                    log.borrow_mut().push((address, block));
                    Ret::default()
                });
            }
            let path = path_object(e);
            let data = data_object(e);
            e.mem.set_u32(data + 0x18, path);
            e.mem.set_f32(data + 0x1c, setup.friction);
            e.mem.set_u8(data + 0x20, setup.orientation as u8);
            let record = e.mem.alloc(0x40);
            e.mem
                .set_f32(record + 0x38, 0.125 + case.word(0) as f32 * 0.25);
            let input = e.mem.alloc(0x70);
            e.mem.set_u32(input + 0x38, 0x6000);
            e.mem.set_u32(input + 0x3c, 0x6100);
            e.mem.set_u32(input + 0x64, record);
            let output = e.mem.alloc(0x10);
            args![data, input, output].to_vec()
        })
        .goes_by_address(&[0x00d6_f2b0, 0x00dc_f100])
        .run()
        .assert_same();
    }
}
mod hkppredgskcylinderagent3_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppredgskcylinderagent3_callback;
    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const BODY_CELLS: u32 = 0x00d3_3260;

    const CAPSULE_CONSTRUCT: u32 = 0x00d2_2590;

    const CAPSULE_MARGIN: u32 = 0x010c_f218;

    const CHECK_AGAIN_LIMIT: u32 = 0x0101_ffa0;

    const CYLINDER_RADIUS: u32 = 0x00d5_71a0;

    const GSK_CACHE_INIT: u32 = 0x00da_fcd0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SELECT_DISTANCE: u32 = 0x0101_3ea4;

    const SELECT_LIMIT: u32 = 0x0103_c7c8;

    const SEPARATING_NORMAL: u32 = 0x00d4_1930;

    const ALLOCATE: u32 = 0x0900_0100;

    fn body(e: &mut Engine, shape: u32, word2: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, word2);
        body
    }

    fn shape(e: &mut Engine, radius: f32) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_f32(shape + 0x10, radius);
        store_vec(e, shape + 0x30, [0.0, 0.0, 2.0, 0.0]);
        shape
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    #[test]
    fn separating_distance_using_capsule_representations() {
        Diff::new(entry!(0x00d4_0be0, hkppredgskcylinderagent3_callback::separating_distance_using_capsule_representations(Ptr, Ptr, Ptr) -> f32)).goes_by_address(&[0x00d3_3260,0x00c8_5750,0x00d5_71a0,0x00da_fcd0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x0101_1000,
            0x0101_3000,
            0x0101_6000,
            0x0101_7000,
            0x0101_f000,
            0x0103_c000,
            0x010c_f000,
            0x0126_8000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.mem.set_f32(SELECT_DISTANCE, 0.01);
        e.mem.set_f64(CHECK_AGAIN_LIMIT, 0.1);
        e.mem.set_f64(SELECT_LIMIT, 0.05);
        e.mem.set_f64(CAPSULE_MARGIN, f64::from(0.002f32));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(CYLINDER_RADIUS, |_, _| Ret {
            st0: 0.25,
            ..Ret::default()
        });
        e.register(CAPSULE_CONSTRUCT, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(REMOVE_REFERENCE, |_, _| Ret::default());
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.mem.set_u32(PROFILE_SLOT, 3);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });


        let shapes = [shape(e, 0.5), shape(e, 0.75)];
        let bodies = [
            body(e, shapes[0], 0x1111),
            body(e, shapes[1], 0x2222),
        ];
        let agent = e.mem.alloc(0x100);
        for (offset, value) in [(0x60, 1), (0x70, 2), (0x74, 3), (0x78, 4), (0x7c, 5)] {
            e.mem.set_u32(agent + offset, value);
        }
        let entry = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x40);
        e.mem.set_u8(data + 0xb, 1);
        let seen = e.mem.alloc(0x100);
        e.register_double(BODY_CELLS, move |e, a| {
            e.mem.set_u32(a[0], bodies[0]);
            e.mem.set_u32(a[0] + 4, bodies[1]);
            Ret::default()
        });
        let variation = case.word(0);
        e.register_double(SEPARATING_NORMAL, move |e, a| {
            let record = e.mem.u32(a[0]);
            e.mem.set_u32(seen, record);
            e.mem.set_u32(seen + 4, e.mem.u32(record));
            e.mem.set_u32(seen + 8, e.mem.u32(a[0] + 4));
            for (index, offset) in [0x60, 0x70, 0x74, 0x78, 0x7c].into_iter().enumerate() {
                e.mem
                    .set_u32(seen + 0x10 + 4 * index as u32, e.mem.u32(a[0] + offset));
            }
            e.mem.set_f32(a[3] + 0xc, 0.375 + variation as f32 * 0.25);
            Ret::default()
        });
        e.register(GSK_CACHE_INIT, |_, _| Ret::default());
args![agent, entry, data].to_vec()
}).goes_by_address(&[0x00d2_2590, 0x00d4_1930])
.run().assert_same();
    }
}
mod hkpprismaticconstraintdata_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkpprismaticconstraintdata_callback;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;

    const IS_ORTHONORMAL: u32 = 0x00cb_2e70;

    const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    #[test]
    fn prismatic_is_valid() {
        Diff::new(entry!(0x00d4_fdd0, hkpprismaticconstraintdata_callback::prismatic_is_valid(Ptr, u32) -> u32)).goes_by_address(&[0x00cb_2e70]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let answers: [u8; 2] = [1, 1];
let limits: [f32; 2] = [-1.0, 1.0];


        for page in [0x0101_1000, 0x0101_6000, 0x0101_7000] {
            e.map(page, 0x1000);
        }
        e.map(0x0104_d000, 0x2000);
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        for address in [
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            GET_CONSTRAINT_INFO_UTIL,
            SET_TRANSFORMED_INVERSE_POS,
        ] {
            e.register(address, |_, _| Ret::default());
        }


        e.mem.set_f32(ORTHONORMAL_EPSILON, 0.001 + case.word(0) as f32 * 0.25);
        let data = e.mem.alloc(0x100);
        e.mem.set_f32(data + 0xc8, limits[0]);
        e.mem.set_f32(data + 0xcc, limits[1]);
        let queue = Rc::new(RefCell::new(answers.to_vec()));
        e.register_double(IS_ORTHONORMAL, move |e, a| {
            let answer = queue.borrow_mut().remove(0);
            e.mem.set_u8(a[1], answer);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let valid = e.mem.alloc(8);
        e.mem.set_u8(valid, 0xaa);
args![data, valid].to_vec()
}).run().assert_same();
    }
}
mod hkpprismaticconstraintdata_contact {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkpprismaticconstraintdata_contact;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec(e, at, v);
        at
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn prismatic_set_in_body_space() {
        Diff::new(entry!(
            0x00d4_fba0,
            hkpprismaticconstraintdata_contact::prismatic_set_in_body_space(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [0x0101_1000, 0x0101_6000, 0x0101_7000] {
                e.map(page, 0x1000);
            }
            e.map(0x0104_d000, 0x2000);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                GET_CONSTRAINT_INFO_UTIL,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let data = e.mem.alloc(0x100);
            let pivot_a = vector(e, [1.0, 2.0, 3.0, 4.0]);
            let pivot_b = vector(e, [5.0, 6.0, 7.0, 8.0]);
            let axis_a = vector(e, [2.0, 0.0, 0.0, 0.0]);
            let axis_b = vector(e, [0.0, 0.0, 5.0, 0.0]);
            let second_a = vector(e, [0.0, 3.0, 0.0, 0.0]);
            let second_b = vector(e, [5.0 + case.word(0) as f32 * 0.25, 0.0, 0.0, 0.0]);
            args![data, pivot_a, pivot_b, axis_a, axis_b, second_a, second_b].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkppoweredchaindata_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppoweredchaindata_conversion;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BALL_CURSOR: u32 = 0x00dd_13d0;

    const CALC_MOTOR_DATA: u32 = 0x00dc_fff0;

    const FINISH_JACOBIANS: u32 = 0x00df_21c0;

    const HEADER_RECORD: u32 = 0x00d6_f2b0;

    const LOAD_VELOCITY_ACCUMULATORS: u32 = 0x00dc_ee70;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MOTOR_BEGIN_JACOBIAN: u32 = 0x00d6_cd70;

    const MOTOR_CURSOR: u32 = 0x00dd_13e0;

    const NEGATE_XYZ: u32 = 0x010c_4c00;

    const QUATERNION_SET: u32 = 0x00cb_26e0;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const ROTATION_FROM_QUATERNION: u32 = 0x00cb_2d90;

    const STABILIZED_BALL_SOCKET: u32 = 0x00dc_fc00;

    struct FinishCall {
        _block: Vec<u32>,
        _indices: Vec<u32>,
        _flag_bytes: Vec<u8>,
    }

    const MOTOR_TABLE_DOUBLE: u32 = 0x0900_0228;

    #[derive(Default)]
    struct Seen {
        ball: Vec<BallCall>,
        products: Vec<Vec4>,
        begin: Vec<(u32, Vec4, u32)>,
        calc: Vec<(u32, Vec<u32>)>,
        finish: Vec<FinishCall>,
        table_arguments: Vec<u32>,
    }

    struct Setup {
        _seen: Rc<RefCell<Seen>>,
        _allocator: u32,
        _frees: Log,
        this: u32,
        input: u32,
        output: u32,
        _cursors: u32,
        _cells: u32,
        _flags: u32,
        _bodies: Vec<u32>,
    }

    fn install_router(e: &mut Engine) -> (u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            frees.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (allocator, log)
    }

    type BallCall = (Vec<u32>, Vec4, Vec4, Vec<u32>);

    const FREE_SLOT_DOUBLE: u32 = 0x0900_0210;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    #[test]
    fn powered_chain_build_jacobian() {
        Diff::new(entry!(
            0x00e3_ba40,
            hkppoweredchaindata_conversion::powered_chain_build_jacobian(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let count: u32 = 2;
            let links = count.saturating_sub(1);
            let flag: u8 = 1;
            let persisted: Vec4 = [0.0, 0.0, 1.0, 0.0];
            for page in [
                0x0101_8000,
                0x010d_0000,
                0x0101_e000,
                0x0126_8000,
                0x010c_4000,
            ] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            for lane in 0..3 {
                e.mem.set_u32(NEGATE_XYZ + 4 * lane, 0x8000_0000);
            }
            let (allocator, frees) = install_router(e);
            let seen = Rc::new(RefCell::new(Seen::default()));
            let bodies: Vec<u32> = (0..count).map(|_| e.mem.alloc(0x110)).collect();
            let matrix_a = bodies[0] + 0xf0;
            for address in [HEADER_RECORD, LOAD_VELOCITY_ACCUMULATORS] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(BALL_CURSOR, |_, _| Ret {
                eax: 0x1000,
                ..Ret::default()
            });
            let cursors = e.mem.alloc(0x60 * links + 0x100);
            e.register_double(MOTOR_CURSOR, move |_, _| Ret {
                eax: cursors,
                ..Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(STABILIZED_BALL_SOCKET, move |e, a| {
                let copy: Vec<u32> = (0..0x20).map(|i| e.mem.u32(a[3] + 4 * i)).collect();
                let call = (a.to_vec(), load_vec(e, a[0]), load_vec(e, a[1]), copy);
                log.borrow_mut().ball.push(call);
                Ret::default()
            });
            e.register_double(QUATERNION_SET, move |e, a| {
                let q = if a[1] == matrix_a {
                    [0.0, 0.0, 0.0, 1.0]
                } else {
                    [0.0, 1.0, 0.0, 0.0]
                };
                store_vec(e, a[0], q);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                log.borrow_mut().products.push(load_vec(e, a[1]));
                let second = load_vec(e, a[2]);
                store_vec(e, a[0], second);
                Ret::default()
            });
            e.register_double(ROTATION_FROM_QUATERNION, |e, a| {
                store_vec(e, a[0], [1.0, 0.0, 0.0, 0.0]);
                store_vec(e, a[0] + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, a[0] + 0x20, [0.0, 0.0, 1.0, 0.0]);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(MOTOR_BEGIN_JACOBIAN, move |e, a| {
                let call = (a[2], load_vec(e, a[0]), a[1]);
                log.borrow_mut().begin.push(call);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(CALC_MOTOR_DATA, move |e, a| {
                let query: Vec<u32> = (1..6).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                log.borrow_mut().calc.push((a[0], query));
                for (i, value) in [0.5f32, 1.5, 2.5, 3.5, 4.5, 5.5].into_iter().enumerate() {
                    e.mem.set_f32(a[2] + 4 * i as u32, value);
                }
                Ret::default()
            });
            let table = e.mem.alloc(0x80 * links + 0x80);
            for link in 0..links {
                for axis in 0..3 {
                    let pair = table + 0x18 + 0x30 * link + 8 * axis;
                    e.mem.set_u32(pair, 0x11 + 0x10 * axis);
                    e.mem.set_u32(pair + 4, 0x12 + 0x10 * axis);
                }
            }
            let log = Rc::clone(&seen);
            e.register_double(MOTOR_TABLE_DOUBLE, move |_, a| {
                log.borrow_mut().table_arguments.push(a[1]);
                Ret {
                    eax: table,
                    ..Ret::default()
                }
            });
            let log = Rc::clone(&seen);
            e.register_double(FINISH_JACOBIANS, move |e, a| {
                let block: Vec<u32> = (0..13).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
                let indices = (0..block[0].min(3) + 1)
                    .map(|i| e.mem.u32(block[7] + 4 * i))
                    .collect();
                let flag_bytes = (0..block[0])
                    .map(|i| e.mem.u8(block[9] + 0x40 * i))
                    .collect();
                log.borrow_mut().finish.push(FinishCall {
                    _block: block,
                    _indices: indices,
                    _flag_bytes: flag_bytes,
                });
                Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x28, MOTOR_TABLE_DOUBLE);
            let this = e.mem.alloc(0x60);
            e.mem.set_u32(this, vtable);
            let entries = e.mem.alloc(0x50 * links + 0x50);
            e.mem.set_u32(this + 0x18, entries);
            e.mem.set_u32(this + 0x1c, links);
            for (i, value) in [0.5f32, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5]
                .into_iter()
                .enumerate()
            {
                e.mem.set_f32(this + 0x24 + 4 * i as u32, value);
            }
            for link in 0..links {
                let entry = entries + 0x50 * link;
                store_vec(e, entry, [1.0, 2.0, 3.0, 0.0]);
                store_vec(e, entry + 0x10, [4.0, 5.0, 6.0, 0.0]);
                store_vec(e, entry + 0x20, [0.0, 0.0, 0.0, 1.0]);
                store_vec(e, entry + 0x30, [0.0, 1.0, 0.0, 0.0]);
                for (i, motor) in [0xaau32, 0xbb, 0xcc].into_iter().enumerate() {
                    e.mem.set_u32(entry + 0x40 + 4 * i as u32, motor);
                }
                e.mem.set_u8(entry + 0x4c, flag);
            }
            for (i, &body) in bodies.iter().enumerate() {
                e.mem.set_u32(body + 0xa4, 100 + i as u32);
                let shift = if i == 0 { 10.0 } else { 100.0 };
                for row in 0..3 {
                    let mut v = [0.0f32; 4];
                    v[row] = 1.0;
                    store_vec(e, body + 0xf0 + 0x10 * row as u32, v);
                }
                store_vec(e, body + 0x120, [shift, shift * 2.0, shift * 3.0, 1.0]);
            }
            let list = e.mem.alloc(4 * count);
            for (i, &body) in bodies.iter().enumerate() {
                e.mem.set_u32(list + 4 * i as u32, body);
            }
            let side = e.mem.alloc(0x40);
            let flags = e.mem.alloc(0x30 * links + 0x100);
            e.mem.set_u32(side + 0x1c, flags);
            for link in 0..links {
                e.mem
                    .set_u8(flags + 0x30 * links + link, 0x50 + (link & 0xf) as u8);
            }
            let chain = e.mem.alloc(0x50);
            e.mem.set_u32(chain + 0x14, bodies[0]);
            e.mem.set_u32(chain + 0x30, side);
            e.mem.set_u32(chain + 0x38, list);
            e.mem.set_u32(chain + 0x3c, count);
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 4, 2.0);
            e.mem.set_f32(input + 8, 3.0 + case.word(0) as f32 * 0.25);
            e.mem.set_u32(input + 0x30, 1000);
            e.mem.set_u32(input + 0x60, chain);
            let cells = e.mem.alloc(0x40 * links + 0x100);
            e.mem.set_u32(input + 0x64, cells);
            store_vec(e, cells + ((links + 3) & !3) + 3 * links * 16, persisted);
            let output = e.mem.alloc(0x20);
            e.mem.set_u32(output, 0x77);
            let s = Setup {
                _seen: seen,
                _allocator: allocator,
                _frees: frees,
                this,
                input,
                output,
                _cursors: cursors,
                _cells: cells,
                _flags: flags,
                _bodies: bodies,
            };
            args![s.this, s.input, s.output].to_vec()
        })
        .goes_by_address(&[
            0x00d6_f2b0,
            0x00c8_5750,
            0x00dd_13d0,
            0x00dd_13e0,
            0x00dc_ee70,
            0x00cb_26e0,
            0x00c6_6320,
            0x00e3_b680,
            0x00cb_2d90,
            0x00dc_fff0,
            0x00df_21c0,
        ])
        .goes_by_address(&[0x00dc_fc00, 0x00d6_cd70])
        .run()
        .assert_same();
    }
}
mod hkppredgskagent3_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppredgskagent3_conversion;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GSK_REFRESH_CACHE: u32 = 0x00da_9790;

    const GSK_SOLVE: u32 = 0x00da_ad40;

    const SLOT_GET_VERTICES: u32 = 0x3c;

    const FAKE_VERTICES_A: u32 = 0x0900_0501;

    const FAKE_VERTICES_B: u32 = 0x0900_0502;

    type Seen<T> = Rc<RefCell<Vec<T>>>;

    struct SepWorld {
        pair: u32,
        data: u32,
        out: u32,
        _solver_words: Seen<u32>,
    }

    fn body(e: &mut Engine, slot: u32, rows: [Vec4; 4]) -> u32 {
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + SLOT_GET_VERTICES, slot);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape, table);
        let motion = e.mem.alloc(0x40);
        for (index, row) in rows.into_iter().enumerate() {
            store_vec(e, motion + 0x10 * index as u32, row);
        }
        let body = e.mem.alloc(0x60);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }

    fn vertex_source(e: &mut Engine, slot: u32, seed: f32) {
        e.register_double(slot, move |e, a| {
            for index in 0..a[2] {
                store_vec(e, a[3] + 0x10 * index, [seed + index as f32, 0.0, 0.0, 9.0]);
            }
            Ret::default()
        });
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn hkp_pred_gsk_agent3_sep_normal() {
        Diff::new(entry!(
            0x00d4_1930,
            hkppredgskagent3_conversion::hkp_pred_gsk_agent3_sep_normal(Ptr, u32, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let result: Vec4 = [1.0, 2.0, 3.0, 10.0];
            let refresh: u32 = 0;
            let body_a = body(
                e,
                FAKE_VERTICES_A,
                [
                    [1.0, 2.0, 3.0, 4.0],
                    [5.0, 6.0, 7.0, 8.0],
                    [9.0, 10.0, 11.0, 12.0],
                    [0.0; 4],
                ],
            );
            let body_b = body(e, FAKE_VERTICES_B, [[0.0; 4]; 4]);
            let shape_a = e.mem.u32(body_a);
            let shape_b = e.mem.u32(body_b);
            e.mem.set_f32(shape_a + 0x10, 0.25);
            e.mem.set_f32(shape_b + 0x10, 0.5);
            vertex_source(e, FAKE_VERTICES_A, 1.0);
            vertex_source(e, FAKE_VERTICES_B, 5.0 + case.word(0) as f32 * 0.25);
            let pair = e.mem.alloc(0x40);
            e.mem.set_u32(pair, body_a);
            e.mem.set_u32(pair + 4, body_b);
            let data = e.mem.alloc(0x40);
            e.mem.set_u8(data + 8, 2);
            e.mem.set_u8(data + 9, 3);
            e.mem.set_u8(data + 0xa, 0xa5);
            let out = e.mem.alloc(0x10);
            let solver_words: Seen<u32> = Rc::default();
            let sink = solver_words.clone();
            e.register_double(GSK_SOLVE, move |e, a| {
                sink.borrow_mut()
                    .extend((0..6).map(|i| e.mem.u32(a[0] + 4 * i)));
                store_vec(e, a[4], result);
                e.mem.set_u32(a[0] + 0x14, refresh);
                Ret::default()
            });
            e.register_double(GSK_REFRESH_CACHE, |_, _| Ret::default());
            let w = SepWorld {
                pair,
                data,
                out,
                _solver_words: solver_words,
            };
            args![w.pair, 0u32, w.data, w.out].to_vec()
        })
        .goes_by_address(&[0x00da_ad40])
        .run()
        .assert_same();
    }
}
mod hkppoweredchaindata_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppoweredchaindata_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const NEGATE_XYZ: u32 = 0x010c_4c00;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const ATOM_INIT: u32 = 0x00d2_1ce0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn install_router(e: &mut Engine) -> (u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            frees.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (allocator, log)
    }

    const FREE_SLOT_DOUBLE: u32 = 0x0900_0210;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn quaternion_difference_flips_when_the_dot_product_is_negative() {
        Diff::new(entry!(0x00e3_b680, hkppoweredchaindata_dispatch::quaternion_difference_flips_when_the_dot_product_is_negative(u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                for page in [
                    0x0101_8000,
                    0x010d_0000,
                    0x0101_e000,
                    0x0126_8000,
                    0x010c_4000,
                ] {
                    e.map(page, 0x1000);
                }
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }
                for lane in 0..3 {
                    e.mem.set_u32(NEGATE_XYZ + 4 * lane, 0x8000_0000);
                }

                let (a, b, out) = (e.mem.alloc(0x10), e.mem.alloc(0x10), e.mem.alloc(0x10));
                store_vec(e, a, [1.0, 2.0, 3.0, 4.0]);
                store_vec(e, b, [5.0, 6.0, 7.0, 8.0 + case.word(0) as f32 * 0.25]);
                args![a, b, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn flag_constructor_initialises_the_atom_twice_only_when_the_flag_is_set() {
        Diff::new(entry!(0x00e3_b960, hkppoweredchaindata_dispatch::flag_constructor_initialises_the_atom_twice_only_when_the_flag_is_set(Ptr, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                for page in [
                    0x0101_8000,
                    0x010d_0000,
                    0x0101_e000,
                    0x0126_8000,
                    0x010c_4000,
                ] {
                    e.map(page, 0x1000);
                }
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }
                for lane in 0..3 {
                    e.mem.set_u32(NEGATE_XYZ + 4 * lane, 0x8000_0000);
                }

                e.register_double(ATOM_INIT, |_, _| Ret::default());
                let this = e.mem.alloc(0x50);
                e.mem.set_u32(this + 0xc + 8, 0x1234+case.word(0));
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn destructor_releases_every_motor_and_frees_the_array() {
        Diff::new(entry!(
            0x00e3_b9a0,
            hkppoweredchaindata_dispatch::destructor_releases_every_motor_and_frees_the_array(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [
                0x0101_8000,
                0x010d_0000,
                0x0101_e000,
                0x0126_8000,
                0x010c_4000,
            ] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            for lane in 0..3 {
                e.mem.set_u32(NEGATE_XYZ + 4 * lane, 0x8000_0000);
            }

            e.register_double(REMOVE_REFERENCE, |_, _| Ret::default());
            let (_, _frees) = install_router(e);
            let this = e.mem.alloc(0x40);
            let data = e.mem.alloc(0x50 * 3);
            e.mem.set_u32(this + 0x18, data);
            e.mem.set_u32(this + 0x1c, 2);
            e.mem.set_u32(this + 0x20, 3);
            for (slot, motor) in [
                (0x40, 0xa1),
                (0x48, 0xa3),
                (0x90, 0xb1),
                (0x94, 0xb2),
                (0x98, 0xb3 + case.word(0)),
            ] {
                e.mem.set_u32(data + slot, motor);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpprismaticconstraintdata_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkpprismaticconstraintdata_geometry;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec(e, at, v);
        at
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn world_space_setup_builds_a_basis_from_the_axis() {
        Diff::new(entry!(
            0x00d4_f8f0,
            hkpprismaticconstraintdata_geometry::world_space_setup_builds_a_basis_from_the_axis(
                Ptr, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let identity = [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ];
            let turned = [
                [0.0, -1.0, 0.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ];
            let cases = [
                ([0.0, 0.0, 2.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
                ([3.0, 0.0, 4.0], [0.8, 0.0, -0.6], [0.0, 1.0, 0.0]),
                (
                    [1.0, 1.0, 0.0],
                    [
                        -std::f32::consts::FRAC_1_SQRT_2,
                        std::f32::consts::FRAC_1_SQRT_2,
                        0.0,
                    ],
                    [0.0, 0.0, 1.0],
                ),
            ];
            let (axis, _perpendicular, _third) = cases[0];

            for page in [0x0101_1000, 0x0101_6000, 0x0101_7000] {
                e.map(page, 0x1000);
            }
            e.map(0x0104_d000, 0x2000);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                GET_CONSTRAINT_INFO_UTIL,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, |_, _| Ret::default());
            }

            let data = e.mem.alloc(0x100);
            let a = e.mem.alloc(0x30);
            let b = e.mem.alloc(0x30);
            for (index, (row_a, row_b)) in identity.into_iter().zip(turned).enumerate() {
                store_vec(e, a + 0x10 * index as u32, row_a);
                store_vec(e, b + 0x10 * index as u32, row_b);
            }
            let pivot = vector(e, [1.0, 2.0, 3.0 + case.word(0) as f32 * 0.25, 0.0]);
            let axis_vector = vector(e, [axis[0], axis[1], axis[2], 0.0]);
            args![data, a, b, pivot, axis_vector].to_vec()
        })
        .goes_by_address(&[0x00c7_f690])
        .run()
        .assert_same();
    }
}
mod hkppulleyconstraintdata_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppulleyconstraintdata_geometry;
    use engine_typed::havok::HAVOK;
    #[test]
    fn pulley_is_valid() {
        Diff::new(
            entry!(0x00de_ef90, hkppulleyconstraintdata_geometry::pulley_is_valid(Ptr, u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let data = e.mem.alloc(0x80);
            let valid = e.mem.alloc(8);
            let cases = [
                (1.0, 2.0, 1),
                (0.0, 2.0, 0),
                (1.0, 0.0, 0),
                (-1.0, 2.0, 0),
                (1.0, -0.5, 0),
                (f32::NAN, 2.0, 0),
                (1.0 + case.word(0) as f32 * 0.25, f32::NAN, 0),
                (f32::MIN_POSITIVE, f32::INFINITY, 1),
            ];
            let (first, second, _expected) = cases[0];
            e.mem.set_f32(data + 0x70, first);
            e.mem.set_f32(data + 0x74, second);
            e.mem.set_u8(valid, 0xaa);
            args![data, valid].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkppredgskagent3_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppredgskagent3_group;
    const GSK_INIT_OTHER: u32 = 0x00da_fcd0;

    const GSK_INIT_TYPE_3: u32 = 0x00da_fe70;

    fn shape_pair(e: &mut Engine, shape_type: u32) -> (u32, u32, u32) {
        let shape_a = e.mem.alloc(0x20);
        let shape_b = e.mem.alloc(0x20);
        e.mem.set_u32(shape_b + 0xc, shape_type);
        let body_a = e.mem.alloc(0x10);
        let body_b = e.mem.alloc(0x10);
        e.mem.set_u32(body_a, shape_a);
        e.mem.set_u32(body_b, shape_b);
        let pair = e.mem.alloc(0x40);
        e.mem.set_u32(pair, body_a);
        e.mem.set_u32(pair + 4, body_b);
        (pair, shape_a, shape_b)
    }

    #[test]
    fn hkp_pred_gsk_agent3_create() {
        Diff::new(entry!(0x00d4_18d0, hkppredgskagent3_group::hkp_pred_gsk_agent3_create(Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

let (shape_type, used, unused) = [
            (3, GSK_INIT_TYPE_3, GSK_INIT_OTHER),
            (4, GSK_INIT_OTHER, GSK_INIT_TYPE_3),
        ] [0];




            let (pair, _shape_a, _shape_b) = shape_pair(e, shape_type);
            let entry = e.mem.alloc(0x10);
            e.mem.set_u8(entry + 2, 5);
            let data = e.mem.alloc(0x40);
            e.mem.set_u8(data + 0xb, 0xff);
            let builder = [used, unused][0];
        let variation = case.word(0);
                e.register_double(builder, move |e, a| {
                    e.mem.set_u32(a[0] + 0xc, 0x0707_0707+variation);
                    Ret::default()
                });


args![pair, entry, data].to_vec()
}).run().assert_same();
    }
}
mod hkppointtoplaneconstraintdata_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppointtoplaneconstraintdata_link;
    const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;

    const ROTATE_BY_MATRIX: u32 = 0x004b_4ab0;

    const VECTOR_SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    #[test]
    fn world_space_variant_transforms_the_pivot_twice_and_rotates_the_normal() {
        Diff::new(entry!(0x00d8_47c0, hkppointtoplaneconstraintdata_link::world_space_variant_transforms_the_pivot_twice_and_rotates_the_normal(Ptr, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00c7_f690,0x004b_4ab0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x0101_1000, 0x0101_7000, 0x0101_6000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(0x0101_1d78, 0.0);
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        e.mem.set_f32(ORTHONORMAL_EPSILON, 0.001);


        e.register_double(VECTOR_SET_TRANSFORMED_INVERSE_POS, |e, args| {

            e.mem.set_u32(args[0], args[1]);
            Ret::default()
        });
        let variation = case.word(0);
        e.register_double(ROTATE_BY_MATRIX, move |e, args| {
            for (lane, value) in [0.0f32, 0.0, 2.0 + variation as f32 * 0.25, 0.0].into_iter().enumerate() {
                e.mem.set_f32(args[0] + 4 * lane as u32, value);
            }
            Ret::default()
        });
        let data = e.mem.alloc(0xb0);
        e.mem.set_u8(data + 0xa2, 0);
        let (ta, tb, pivot, normal) = (
            e.mem.alloc(0x40),
            e.mem.alloc(0x40),
            e.mem.alloc(0x10),
            e.mem.alloc(0x10),
        );
args![data, ta, tb, pivot, normal].to_vec()
}).run().assert_same();
    }
}
mod hkpprimitivedrawer_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkpprimitivedrawer_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ARROW_HEAD_SCALE: u32 = 0x010c_4ab0;

    const EIGHTH_TURN: u32 = 0x0106_4f60;

    const FULL_TURN: u32 = 0x0101_ff48;

    const NEGATIVE_QUARTER_TURN: u32 = 0x0101_6b78;

    const PLANE_SCALE: u32 = 0x010e_acc0;

    const QUARTER_TURN: u32 = 0x0101_ff38;

    const QUATERNION_SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    const ROTATION_BIAS: u32 = 0x010c_71e0;

    const ROTATION_SET_AXIS_ANGLE: u32 = 0x00cb_2e30;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const HANDLER_VTABLE: u32 = 0x0900_0200;

    const LINE: u32 = 0x0900_0100;

    type LineLog = Rc<RefCell<Vec<Line>>>;

    fn rotation_rows(axis: Vec4, angle: f32) -> [Vec4; 3] {
        let [x, y, z] = [f64::from(axis[0]), f64::from(axis[1]), f64::from(axis[2])];
        let (s, c) = f64::from(angle).sin_cos();
        let t = 1.0 - c;
        let rows = [
            [c + x * x * t, x * y * t - z * s, x * z * t + y * s],
            [x * y * t + z * s, c + y * y * t, y * z * t - x * s],
            [x * z * t - y * s, y * z * t + x * s, c + z * z * t],
        ];
        rows.map(|row| [row[0] as f32, row[1] as f32, row[2] as f32, 0.0])
    }

    fn vector(e: &mut Engine, v: Vec4) -> Ptr {
        let at = e.mem.alloc(16);
        store_vec(e, at, v);
        Ptr::new(at)
    }

    type Line = (Vec4, Vec4, [u32; 3]);

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) fn sum3(v: Vec4) -> f32 {
        v[2] + (v[1] + v[0])
    }

    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    fn heap(e: &mut Engine) -> u32 {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(16)),
            ..Ret::default()
        });
        e.register_double(EASY_FREE, |_, _| Ret::default());
        allocator
    }

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn hkp_primitive_drawer_draw_semi_circle() {
        Diff::new(entry!(
            0x00e1_0a20,
            hkpprimitivedrawer_link::hkp_primitive_drawer_draw_semi_circle(
                Ptr, Ptr, Ptr, Ptr, f32, f32, f32, i32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2e30, 0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0101_f000,
                0x0106_4000,
                0x010c_4000,
                0x010c_7000,
                0x010e_a000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_u32(EIGHTH_TURN, 0x3f49_0fdb);
            e.mem.set_u32(NEGATIVE_QUARTER_TURN, 0xbfc9_0fdb);
            e.mem.set_u32(QUARTER_TURN, 0x3fc9_0fdb);
            e.mem
                .set_f64(FULL_TURN, f64::from_bits(0x4019_21fb_6000_0000));
            e.mem
                .set_f64(ARROW_HEAD_SCALE, f64::from_bits(0x3fd5_4fdf_4000_0000));
            e.mem
                .set_f64(PLANE_SCALE, f64::from_bits(0x3fe6_a0a5_2000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            e.register_double(QUATERNION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            e.register_double(ROTATION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                for (index, row) in rotation_rows(axis, f32::from_bits(a[2]))
                    .into_iter()
                    .enumerate()
                {
                    store_vec(e, a[0] + 0x10 * index as u32, row);
                }
                Ret::default()
            });
            e.register_double(SET_ROTATED_DIR, |e, a| {
                let vector = load_vec(e, a[2]);
                let out: Vec4 = std::array::from_fn(|lane| {
                    if lane < 3 {
                        let row = load_vec(e, a[1] + 0x10 * lane as u32);
                        sum3(zip_with(row, vector, |x, y| x * y))
                    } else {
                        0.0
                    }
                });
                store_vec(e, a[0], out);
                Ret::default()
            });
            let handler = e.mem.alloc(8);
            e.put_vtable(HANDLER_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, LINE]);
            e.mem.set_u32(handler, HANDLER_VTABLE);
            let drawer = e.mem.alloc(8);
            e.mem.set_u32(drawer, handler);
            let log = LineLog::default();
            let sink = log.clone();
            e.register_double(LINE, move |e, a| {
                assert_eq!(a[0], handler);
                sink.borrow_mut()
                    .push((load_vec(e, a[1]), load_vec(e, a[2]), [a[3], a[4], a[5]]));
                Ret::default()
            });

            let (drawer, _log) = (drawer, log);
            let center = vector(e, [1.0, 1.0, 1.0, 0.0]);
            let axis = vector(e, [0.0, 0.0, 3.0, 0.0]);
            let start = vector(e, [2.0, 0.0, 0.0, 0.0]);
            args![
                drawer,
                center,
                axis,
                start,
                0.5f32,
                0.5f32 + std::f32::consts::PI,
                2.0f32 + case.word(0) as f32 * 0.25,
                4i32,
                7u32,
                8u32,
                9u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn crosshair_draws_a_line_along_each_row() {
        Diff::new(entry!(
            0x00e1_0bf0,
            hkpprimitivedrawer_link::crosshair_draws_a_line_along_each_row(
                Ptr, Ptr, Ptr, f32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0101_f000,
                0x0106_4000,
                0x010c_4000,
                0x010c_7000,
                0x010e_a000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_u32(EIGHTH_TURN, 0x3f49_0fdb);
            e.mem.set_u32(NEGATIVE_QUARTER_TURN, 0xbfc9_0fdb);
            e.mem.set_u32(QUARTER_TURN, 0x3fc9_0fdb);
            e.mem
                .set_f64(FULL_TURN, f64::from_bits(0x4019_21fb_6000_0000));
            e.mem
                .set_f64(ARROW_HEAD_SCALE, f64::from_bits(0x3fd5_4fdf_4000_0000));
            e.mem
                .set_f64(PLANE_SCALE, f64::from_bits(0x3fe6_a0a5_2000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            e.register_double(QUATERNION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            e.register_double(ROTATION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                for (index, row) in rotation_rows(axis, f32::from_bits(a[2]))
                    .into_iter()
                    .enumerate()
                {
                    store_vec(e, a[0] + 0x10 * index as u32, row);
                }
                Ret::default()
            });
            e.register_double(SET_ROTATED_DIR, |e, a| {
                let vector = load_vec(e, a[2]);
                let out: Vec4 = std::array::from_fn(|lane| {
                    if lane < 3 {
                        let row = load_vec(e, a[1] + 0x10 * lane as u32);
                        sum3(zip_with(row, vector, |x, y| x * y))
                    } else {
                        0.0
                    }
                });
                store_vec(e, a[0], out);
                Ret::default()
            });
            let handler = e.mem.alloc(8);
            e.put_vtable(HANDLER_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, LINE]);
            e.mem.set_u32(handler, HANDLER_VTABLE);
            let drawer = e.mem.alloc(8);
            e.mem.set_u32(drawer, handler);
            let log = LineLog::default();
            let sink = log.clone();
            e.register_double(LINE, move |e, a| {
                assert_eq!(a[0], handler);
                sink.borrow_mut()
                    .push((load_vec(e, a[1]), load_vec(e, a[2]), [a[3], a[4], a[5]]));
                Ret::default()
            });

            let (drawer, _log) = (drawer, log);
            let position = vector(e, [1.0, 2.0, 3.0, 0.0]);
            let rotation = e.mem.alloc(0x30);
            store_vec(e, rotation, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, rotation + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, rotation + 0x20, [0.0, 0.0, 1.0, 0.0]);
            args![
                drawer,
                position,
                rotation,
                2.0f32 + case.word(0) as f32 * 0.25,
                4u32,
                5u32,
                6u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_primitive_drawer_display_arrow() {
        Diff::new(entry!(
            0x00e1_0d50,
            hkpprimitivedrawer_link::hkp_primitive_drawer_display_arrow(
                Ptr, Ptr, Ptr, Ptr, u32, f32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2450])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0101_f000,
                0x0106_4000,
                0x010c_4000,
                0x010c_7000,
                0x010e_a000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_u32(EIGHTH_TURN, 0x3f49_0fdb);
            e.mem.set_u32(NEGATIVE_QUARTER_TURN, 0xbfc9_0fdb);
            e.mem.set_u32(QUARTER_TURN, 0x3fc9_0fdb);
            e.mem
                .set_f64(FULL_TURN, f64::from_bits(0x4019_21fb_6000_0000));
            e.mem
                .set_f64(ARROW_HEAD_SCALE, f64::from_bits(0x3fd5_4fdf_4000_0000));
            e.mem
                .set_f64(PLANE_SCALE, f64::from_bits(0x3fe6_a0a5_2000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            e.register_double(QUATERNION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            e.register_double(ROTATION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                for (index, row) in rotation_rows(axis, f32::from_bits(a[2]))
                    .into_iter()
                    .enumerate()
                {
                    store_vec(e, a[0] + 0x10 * index as u32, row);
                }
                Ret::default()
            });
            e.register_double(SET_ROTATED_DIR, |e, a| {
                let vector = load_vec(e, a[2]);
                let out: Vec4 = std::array::from_fn(|lane| {
                    if lane < 3 {
                        let row = load_vec(e, a[1] + 0x10 * lane as u32);
                        sum3(zip_with(row, vector, |x, y| x * y))
                    } else {
                        0.0
                    }
                });
                store_vec(e, a[0], out);
                Ret::default()
            });
            let handler = e.mem.alloc(8);
            e.put_vtable(HANDLER_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, LINE]);
            e.mem.set_u32(handler, HANDLER_VTABLE);
            let drawer = e.mem.alloc(8);
            e.mem.set_u32(drawer, handler);
            let log = LineLog::default();
            let sink = log.clone();
            e.register_double(LINE, move |e, a| {
                assert_eq!(a[0], handler);
                sink.borrow_mut()
                    .push((load_vec(e, a[1]), load_vec(e, a[2]), [a[3], a[4], a[5]]));
                Ret::default()
            });

            let (drawer, _log) = (drawer, log);
            let from = vector(e, [1.0, 2.0, 3.0, 0.0]);
            let direction = vector(e, [0.0, 0.0, 1.0, 0.0]);
            let half = std::f32::consts::FRAC_1_SQRT_2;
            let axis = vector(e, [half, half, 0.0, 0.0]);
            args![
                drawer,
                from,
                direction,
                axis,
                11u32,
                2.0f32 + case.word(0) as f32 * 0.25,
                12u32,
                13u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_primitive_drawer_display_cone() {
        Diff::new(entry!(
            0x00e1_0f60,
            hkpprimitivedrawer_link::hkp_primitive_drawer_display_cone(
                Ptr, f32, Ptr, Ptr, Ptr, i32, u32, f32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c8_5690, 0x00cb_2450, 0x00c8_56c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0101_f000,
                0x0106_4000,
                0x010c_4000,
                0x010c_7000,
                0x010e_a000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_u32(EIGHTH_TURN, 0x3f49_0fdb);
            e.mem.set_u32(NEGATIVE_QUARTER_TURN, 0xbfc9_0fdb);
            e.mem.set_u32(QUARTER_TURN, 0x3fc9_0fdb);
            e.mem
                .set_f64(FULL_TURN, f64::from_bits(0x4019_21fb_6000_0000));
            e.mem
                .set_f64(ARROW_HEAD_SCALE, f64::from_bits(0x3fd5_4fdf_4000_0000));
            e.mem
                .set_f64(PLANE_SCALE, f64::from_bits(0x3fe6_a0a5_2000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            e.register_double(QUATERNION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            e.register_double(ROTATION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                for (index, row) in rotation_rows(axis, f32::from_bits(a[2]))
                    .into_iter()
                    .enumerate()
                {
                    store_vec(e, a[0] + 0x10 * index as u32, row);
                }
                Ret::default()
            });
            e.register_double(SET_ROTATED_DIR, |e, a| {
                let vector = load_vec(e, a[2]);
                let out: Vec4 = std::array::from_fn(|lane| {
                    if lane < 3 {
                        let row = load_vec(e, a[1] + 0x10 * lane as u32);
                        sum3(zip_with(row, vector, |x, y| x * y))
                    } else {
                        0.0
                    }
                });
                store_vec(e, a[0], out);
                Ret::default()
            });
            let handler = e.mem.alloc(8);
            e.put_vtable(HANDLER_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, LINE]);
            e.mem.set_u32(handler, HANDLER_VTABLE);
            let drawer = e.mem.alloc(8);
            e.mem.set_u32(drawer, handler);
            let log = LineLog::default();
            let sink = log.clone();
            e.register_double(LINE, move |e, a| {
                assert_eq!(a[0], handler);
                sink.borrow_mut()
                    .push((load_vec(e, a[1]), load_vec(e, a[2]), [a[3], a[4], a[5]]));
                Ret::default()
            });

            let (drawer, _log) = (drawer, log);
            let _allocator = heap(e);
            let apex = vector(e, [1.0, 2.0, 3.0, 0.0]);
            let cone_axis = vector(e, [0.0, 0.0, 1.0, 0.0]);
            let tilt_axis = vector(e, [1.0, 0.0, 0.0, 0.0]);
            args![
                drawer,
                0.5f32,
                apex,
                cone_axis,
                tilt_axis,
                4i32,
                21u32,
                2.0f32 + case.word(0) as f32 * 0.25,
                22u32,
                23u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_primitive_drawer_display_plane() {
        Diff::new(entry!(
            0x00e1_1180,
            hkpprimitivedrawer_link::hkp_primitive_drawer_display_plane(
                Ptr, Ptr, Ptr, Ptr, u32, f32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2450, 0x00e1_0d50])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0101_f000,
                0x0106_4000,
                0x010c_4000,
                0x010c_7000,
                0x010e_a000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_u32(EIGHTH_TURN, 0x3f49_0fdb);
            e.mem.set_u32(NEGATIVE_QUARTER_TURN, 0xbfc9_0fdb);
            e.mem.set_u32(QUARTER_TURN, 0x3fc9_0fdb);
            e.mem
                .set_f64(FULL_TURN, f64::from_bits(0x4019_21fb_6000_0000));
            e.mem
                .set_f64(ARROW_HEAD_SCALE, f64::from_bits(0x3fd5_4fdf_4000_0000));
            e.mem
                .set_f64(PLANE_SCALE, f64::from_bits(0x3fe6_a0a5_2000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ROTATION_BIAS + 4 * lane, -0.5);
            }
            e.register_double(QUATERNION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                let (sin, cos) = (f64::from(f32::from_bits(a[2])) / 2.0).sin_cos();
                let sin = sin as f32;
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos as f32],
                );
                Ret::default()
            });
            e.register_double(ROTATION_SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                for (index, row) in rotation_rows(axis, f32::from_bits(a[2]))
                    .into_iter()
                    .enumerate()
                {
                    store_vec(e, a[0] + 0x10 * index as u32, row);
                }
                Ret::default()
            });
            e.register_double(SET_ROTATED_DIR, |e, a| {
                let vector = load_vec(e, a[2]);
                let out: Vec4 = std::array::from_fn(|lane| {
                    if lane < 3 {
                        let row = load_vec(e, a[1] + 0x10 * lane as u32);
                        sum3(zip_with(row, vector, |x, y| x * y))
                    } else {
                        0.0
                    }
                });
                store_vec(e, a[0], out);
                Ret::default()
            });
            let handler = e.mem.alloc(8);
            e.put_vtable(HANDLER_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, LINE]);
            e.mem.set_u32(handler, HANDLER_VTABLE);
            let drawer = e.mem.alloc(8);
            e.mem.set_u32(drawer, handler);
            let log = LineLog::default();
            let sink = log.clone();
            e.register_double(LINE, move |e, a| {
                assert_eq!(a[0], handler);
                sink.borrow_mut()
                    .push((load_vec(e, a[1]), load_vec(e, a[2]), [a[3], a[4], a[5]]));
                Ret::default()
            });

            let (drawer, _log) = (drawer, log);
            let origin = vector(e, [1.0, 2.0, 3.0, 0.0]);
            let axis = vector(e, [0.0, 0.0, 1.0, 0.0]);
            let side = vector(e, [1.0, 0.0, 0.0, 0.0]);
            args![
                drawer,
                origin,
                axis,
                side,
                31u32,
                2.0f32 + case.word(0) as f32 * 0.25,
                32u32,
                33u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpprojectilegun_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkpprojectilegun_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const DEFAULT_RELOAD_TIME: u32 = 0x0101_7870;

    const ENTITY_FN_C9C140: u32 = 0x00c9_c140;

    const ENTITY_FN_C9C540: u32 = 0x00c9_c540;

    const FIRST_PERSON_GUN_CONSTRUCTOR: u32 = 0x00e4_6660;

    const FIRST_PERSON_GUN_COPY: u32 = 0x00e4_66a0;

    const FIRST_PERSON_GUN_DESTRUCTOR: u32 = 0x00e4_66e0;

    const MATRIX_SET_MUL: u32 = 0x00cd_55b0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const RIGID_BODY_SET_TRANSFORM: u32 = 0x00ca_8890;

    const ROTATION_SET_AXIS_ANGLE: u32 = 0x00cb_2e30;

    const TURN_EPSILON: u32 = 0x0107_18c0;

    const TURN_SCALE: u32 = 0x0107_2f80;

    const WORLD_ADD_ENTITY: u32 = 0x00c9_14d0;

    const WORLD_REMOVE_ENTITY: u32 = 0x00c9_1620;

    const ALLOCATOR_TABLE: u32 = 0x0900_0380;

    const GUN_TABLE: u32 = 0x0900_0300;

    const PROJECTILE_TABLE: u32 = 0x0900_0340;

    const SECOND_BASE_TABLE: u32 = 0x0900_03c0;

    const SLOT_AGE: u32 = 0x0900_010c;

    const SLOT_FIRE: u32 = 0x0900_0100;

    const SLOT_FIRST: u32 = 0x0900_0108;

    const SLOT_FREE: u32 = 0x0900_0110;

    const SLOT_SECOND: u32 = 0x0900_0114;

    const SLOT_STEP: u32 = 0x0900_0104;

    fn body(e: &mut Engine, velocity: [f32; 4]) -> u32 {
        let body = e.mem.alloc(0x200);
        let rows = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [5.0, 6.0, 7.0, 0.0],
        ];
        for (index, row) in rows.into_iter().enumerate() {
            for (lane, value) in row.into_iter().enumerate() {
                e.mem
                    .set_f32(body + 0xf0 + 0x10 * index as u32 + 4 * lane as u32, value);
            }
        }
        for (lane, value) in velocity.into_iter().enumerate() {
            e.mem.set_f32(body + 0x1b0 + 4 * lane as u32, value);
        }
        body
    }

    fn fly_doubles(e: &mut Engine) -> (Transforms, Turns) {
        let turns = Turns::default();
        let turn_sink = Rc::clone(&turns);
        e.register_double(ROTATION_SET_AXIS_ANGLE, move |e, a| {
            turn_sink
                .borrow_mut()
                .push((load_vec(e, a[1]), f32::from_bits(a[2])));
            Ret::default()
        });
        e.register(MATRIX_SET_MUL, |e, a| {
            for row in 0..3u32 {
                for lane in 0..4u32 {
                    e.mem
                        .set_f32(a[0] + 0x10 * row + 4 * lane, 10.0 + row as f32);
                }
            }
            Ret::default()
        });
        let log = Transforms::default();
        let sink = Rc::clone(&log);
        e.register_double(RIGID_BODY_SET_TRANSFORM, move |e, a| {
            let transform = std::array::from_fn(|row| {
                std::array::from_fn(|lane| e.mem.f32(a[1] + 0x10 * row as u32 + 4 * lane as u32))
            });
            sink.borrow_mut().push(transform);
            Ret::default()
        });
        (log, turns)
    }

    type Transforms = Rc<RefCell<Vec<[[f32; 4]; 4]>>>;

    type Turns = Rc<RefCell<Vec<(Vec4, f32)>>>;

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    fn gun_with(e: &mut Engine, projectiles: &[(u8, f32)]) -> (u32, Vec<u32>) {
        let gun = e.mem.alloc(0x60);
        e.mem.set_u32(gun, GUN_TABLE);
        let array = e.mem.alloc(4 * projectiles.len().max(1) as u32);
        let mut list = vec![];
        for (index, (flags, age)) in projectiles.iter().enumerate() {
            let projectile = e.mem.alloc(0x30);
            e.mem.set_u32(projectile, PROJECTILE_TABLE);
            e.mem.set_u8(projectile + 0xc, *flags);
            e.mem.set_f32(projectile + 0x14, *age);
            e.mem.set_u32(array + 4 * index as u32, projectile);
            list.push(projectile);
        }
        e.mem.set_u32(gun + 0x2c, array);
        e.mem.set_u32(gun + 0x30, projectiles.len() as u32);
        (gun, list)
    }

    #[test]
    fn hkp_gun_projectile_fly_true() {
        Diff::new(entry!(
            0x00e4_4990,
            hkpprojectilegun_link::hkp_gun_projectile_fly_true(Ptr, f32, f32)
        ))
        .goes_by_address(&[0x00cb_2e30, 0x00cd_55b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0107_1000,
                0x0107_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
            e.mem.set_f32(TURN_EPSILON, 1.0e-5);
            e.mem.set_f64(TURN_SCALE, -5.0);
            e.put_vtable(
                GUN_TABLE,
                &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
            );
            e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
            e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
            for address in [
                SLOT_FIRE,
                SLOT_STEP,
                SLOT_FIRST,
                SLOT_AGE,
                SLOT_FREE,
                SLOT_SECOND,
                REMOVE_REFERENCE,
                WORLD_ADD_ENTITY,
                WORLD_REMOVE_ENTITY,
                ENTITY_FN_C9C540,
                ENTITY_FN_C9C140,
                FIRST_PERSON_GUN_CONSTRUCTOR,
                FIRST_PERSON_GUN_COPY,
                FIRST_PERSON_GUN_DESTRUCTOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let (_transforms, _turns) = fly_doubles(e);
            let body = body(e, [0.0, 2.0, 0.0, 0.0]);
            args![body, 1.0f32, 0.1f32 + case.word(0) as f32 * 0.25].to_vec()
        })
        .goes_by_address(&[0x00ca_8890])
        .run()
        .assert_same();
    }

    #[test]
    fn finished_projectiles_are_released_by_moving_the_last_into_their_place() {
        Diff::new(entry!(0x00e4_4ef0, hkpprojectilegun_link::finished_projectiles_are_released_by_moving_the_last_into_their_place(Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x0101_1000,
            0x0101_6000,
            0x0101_7000,
            0x0107_1000,
            0x0107_2000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
        e.mem.set_f32(TURN_EPSILON, 1.0e-5);
        e.mem.set_f64(TURN_SCALE, -5.0 + case.word(0) as f64 * 0.25);
        e.put_vtable(
            GUN_TABLE,
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
        );
        e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
        e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
        e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
        for address in [
            SLOT_FIRE,
            SLOT_STEP,
            SLOT_FIRST,
            SLOT_AGE,
            SLOT_FREE,
            SLOT_SECOND,
            REMOVE_REFERENCE,
            WORLD_ADD_ENTITY,
            WORLD_REMOVE_ENTITY,
            ENTITY_FN_C9C540,
            ENTITY_FN_C9C140,
            FIRST_PERSON_GUN_CONSTRUCTOR,
            FIRST_PERSON_GUN_COPY,
            FIRST_PERSON_GUN_DESTRUCTOR,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_TABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let _ = allocator;
        let flags = [1, 0, 1, 1, 0];
        let entries: Vec<(u8, f32)> = flags.iter().map(|f| (*f, 0.0)).collect();
        let (gun, _list) = gun_with(e, &entries);
args![gun].to_vec()
}).run().assert_same();
    }
}
mod hkppredgskcylinderagent3_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppredgskcylinderagent3_object;
    type Vec4 = [f32; 4];

    const CAPSULE_CONSTRUCT: u32 = 0x00d2_2590;

    const CAPSULE_MARGIN: u32 = 0x010c_f218;

    const CHECK_AGAIN_LIMIT: u32 = 0x0101_ffa0;

    const CYLINDER_RADIUS: u32 = 0x00d5_71a0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SELECT_DISTANCE: u32 = 0x0101_3ea4;

    const SELECT_LIMIT: u32 = 0x0103_c7c8;

    const ALLOCATE: u32 = 0x0900_0100;

    fn body(e: &mut Engine, shape: u32, word2: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, word2);
        body
    }

    fn shape(e: &mut Engine, radius: f32) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_f32(shape + 0x10, radius);
        store_vec(e, shape + 0x30, [0.0, 0.0, 2.0, 0.0]);
        shape
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn replace_cylinders_with_capsules_in_cd_bodies() {
        Diff::new(entry!(
            0x00d4_0a10,
            hkppredgskcylinderagent3_object::replace_cylinders_with_capsules_in_cd_bodies(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d5_71a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [
                0x0101_1000,
                0x0101_3000,
                0x0101_6000,
                0x0101_7000,
                0x0101_f000,
                0x0103_c000,
                0x010c_f000,
                0x0126_8000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(SELECT_DISTANCE, 0.01);
            e.mem.set_f64(CHECK_AGAIN_LIMIT, 0.1);
            e.mem.set_f64(SELECT_LIMIT, 0.05);
            e.mem.set_f64(CAPSULE_MARGIN, f64::from(0.002f32));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(CYLINDER_RADIUS, |_, _| Ret {
                st0: 0.25,
                ..Ret::default()
            });
            e.register(CAPSULE_CONSTRUCT, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0xe0);
            e.mem.set_u32(PROFILE_SLOT, 3);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let _ = stream;
            let shapes = [shape(e, 0.5), shape(e, 0.75 + case.word(0) as f32 * 0.25)];
            let bodies = [body(e, shapes[0], 0x1111), body(e, shapes[1], 0x2222)];
            let cells = e.mem.alloc(8);
            e.mem.set_u32(cells, bodies[0]);
            e.mem.set_u32(cells + 4, bodies[1]);
            let slots = e.mem.alloc(8);
            e.mem.set_u32(slots, cells);
            e.mem.set_u32(slots + 4, cells + 4);
            let flags = e.mem.alloc(8);
            e.mem.set_u32(flags, 1);
            let saved = e.mem.alloc(8);
            e.mem.set_u32(saved, 0xdead);
            e.mem.set_u32(saved + 4, 0xdead);
            let records = e.mem.alloc(0x20);
            args![flags, saved, slots, records].to_vec()
        })
        .goes_by_address(&[0x00d2_2590])
        .run()
        .assert_same();
    }
}
mod hkppointtopathdrawer_path_display {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppointtopathdrawer_path_display;
    fn load_vec(e: &Engine, p: u32) -> [f32; 4] {
        std::array::from_fn(|i| e.mem.f32(p + 4 * i as u32))
    }

    fn store_vec(e: &mut Engine, p: u32, v: [f32; 4]) {
        for (i, x) in (0u32..).zip(v) {
            e.mem.set_f32(p + 4 * i, x);
        }
    }

    const CALC_PIVOT: u32 = 0x00de_e820;

    const DRAW_BODY_FRAMES: u32 = 0x00de_4530;

    const DRAW_PIVOTS: u32 = 0x00de_44c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const QUARTER: u32 = 0x0101_622c;

    const RGB_FROM_FLOATS: u32 = 0x00ca_bb30;

    const SET_DISPLAY_HANDLER: u32 = 0x00e1_0a10;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;

    const UPDATE_COMMON_PARAMETERS: u32 = 0x00de_47e0;

    const FILL_DOUBLE: u32 = 0x0900_0602;

    const FREE_DOUBLE: u32 = 0x0900_0603;

    const LINE_DOUBLE: u32 = 0x0900_0601;

    #[test]
    fn hkp_point_to_path_drawer_draw_constraint() {
        Diff::new(entry!(
            0x00de_7020,
            hkppointtopathdrawer_path_display::hkp_point_to_path_drawer_draw_constraint(
                Ptr, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(QUARTER, 0.25);
            for address in [
                SET_DISPLAY_HANDLER,
                CALC_PIVOT,
                DRAW_BODY_FRAMES,
                DRAW_PIVOTS,
                TRANSFORM_SET_MUL,
                FREE_DOUBLE,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(UPDATE_COMMON_PARAMETERS, |e, a| {
                store_vec(e, a[2] + 0x30, [4.0, 5.0, 6.0, 7.0]);
                Ret::default()
            });
            e.register_double(SET_TRANSFORMED_POS, |e, a| {
                let point = load_vec(e, a[2]);
                store_vec(e, a[0], [point[0] + 100.0, point[1], point[2], point[3]]);
                Ret::default()
            });
            e.register_double(RGB_FROM_FLOATS, |_, _| Ret {
                eax: 0xc0de_0001,
                ..Ret::default()
            });
            e.register_double(LINE_DOUBLE, |_, _| Ret::default());
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x24, LINE_DOUBLE);
            let handler = e.mem.alloc(0x10);
            e.mem.set_u32(handler, table);
            let allocator_table = e.mem.alloc(0x40);
            e.mem.set_u32(allocator_table + 0x10, FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, allocator_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let data = e.mem.alloc(0x100);
            let points = [
                [1.0, 2.0, 3.0, 1.0],
                [4.0, 5.0, 6.0, 1.0],
                [7.0, 8.0, 9.0, 1.0 + case.word(0) as f32 * 0.25],
            ];
            let capacity = 5u32;
            let buffer = e.mem.alloc(0x10 * points.len() as u32 + 0x10);
            for (index, point) in points.iter().enumerate() {
                store_vec(e, buffer + 0x10 * index as u32, *point);
            }
            let count = points.len() as u32;
            let path_table = e.mem.alloc(0x40);
            e.mem.set_u32(path_table + 0x2c, FILL_DOUBLE);
            let path = e.mem.alloc(0x10);
            e.mem.set_u32(path, path_table);
            e.mem.set_u32(data + 0x18, path);
            e.register_double(FILL_DOUBLE, move |e, a| {
                e.mem.set_u32(a[1], buffer);
                e.mem.set_u32(a[1] + 4, count);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let runtime = e.mem.alloc(0x200);
            let constraint = e.mem.alloc(0x20);
            e.mem.set_u32(constraint + 0xc, data);
            e.mem.set_u32(constraint + 0x14, runtime);
            let drawer = e.mem.alloc(0x100);

            args![drawer, constraint, handler, 11u32, 22u32].to_vec()
        })
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00de_e820,
            0x00de_4530,
            0x00de_44c0,
            0x00cb_2240,
            0x00c7_f640,
            0x00ca_bb30,
            0x00c8_5750,
        ])
        .run()
        .assert_same();
    }
}
mod hkppredgskcylinderagent3_predictive_contacts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppredgskcylinderagent3_predictive_contacts;
    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CAPSULE_CONSTRUCT: u32 = 0x00d2_2590;

    const CAPSULE_MARGIN: u32 = 0x010c_f218;

    const CHECK_AGAIN_LIMIT: u32 = 0x0101_ffa0;

    const CYLINDER_RADIUS: u32 = 0x00d5_71a0;

    const MANIFOLD_CLEANUP: u32 = 0x00da_d640;

    const MANIFOLD_FINISH: u32 = 0x00da_e3a0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PROCESS_NO_TIME_OF_IMPACT: u32 = 0x00db_4180;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SELECT_DISTANCE: u32 = 0x0101_3ea4;

    const SELECT_LIMIT: u32 = 0x0103_c7c8;

    const SEPARATING_NORMAL: u32 = 0x00d4_1930;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const TIME_OF_IMPACT: u32 = 0x00db_60c0;

    const ALLOCATE: u32 = 0x0900_0100;

    const POINTS_A: u32 = 0x0900_0200;

    const POINTS_B: u32 = 0x0900_0210;

    fn body(e: &mut Engine, shape: u32, word2: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, word2);
        body
    }

    fn shape(e: &mut Engine, radius: f32) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_f32(shape + 0x10, radius);
        store_vec(e, shape + 0x30, [0.0, 0.0, 2.0, 0.0]);
        shape
    }

    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    #[test]
    fn pred_gsk_cylinder_agent3_process() {
        Diff::new(entry!(0x00d4_0d80, hkppredgskcylinderagent3_predictive_contacts::pred_gsk_cylinder_agent3_process(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                for page in [
                    0x0101_1000,
                    0x0101_3000,
                    0x0101_6000,
                    0x0101_7000,
                    0x0101_f000,
                    0x0103_c000,
                    0x010c_f000,
                    0x0126_8000,
                ] {
                    e.map(page, 0x1000);
                }
                e.mem.set_f32(ZERO_F32, 0.0);
                e.mem.set_f32(THREE_F32, 3.0);
                e.mem.set_f32(HALF_F32, 0.5);
                e.mem.set_f32(SELECT_DISTANCE, 0.01);
                e.mem.set_f64(CHECK_AGAIN_LIMIT, 0.1);
                e.mem.set_f64(SELECT_LIMIT, 0.05);
                e.mem.set_f64(CAPSULE_MARGIN, f64::from(0.002f32));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(ALLOCATE, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register_double(CYLINDER_RADIUS, |_, _| Ret {
                    st0: 0.25,
                    ..Ret::default()
                });
                e.register_double(CAPSULE_CONSTRUCT, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
                e.register_double(REMOVE_REFERENCE, |_, _| Ret::default());
                let stream = e.mem.alloc(0x100);
                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.mem.set_u32(PROFILE_SLOT, 3);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let rows_a = [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [10.0, 20.0, 30.0, 0.0],
                ];
                let rows_b = [
                    [2.0, 0.0, 0.0, 0.0],
                    [0.0, 2.0, 0.0, 0.0],
                    [0.0, 0.0, 2.0, 0.0],
                    [0.0; 4],
                ];
                let mut shapes = [0; 2];
                let mut bodies = [0; 2];
                for (index, (rows, points)) in [(rows_a, POINTS_A), (rows_b, POINTS_B)]
                    .into_iter()
                    .enumerate()
                {
                    let vtable = e.mem.alloc(0x80);
                    e.mem.set_u32(vtable + 0x3c, points);
                    shapes[index] = shape(e, 0.5);
                    e.mem.set_u32(shapes[index], vtable);
                    let matrix = e.mem.alloc(0x40);
                    for (row, v) in rows.into_iter().enumerate() {
                        store_vec(e, matrix + 16 * row as u32, v);
                    }
                    bodies[index] = body(e, shapes[index], matrix);
                }
                e.register_double(POINTS_A, |e, a| {
                    for k in 0..a[2] {
                        store_vec(e, a[3] + 16 * k, [k as f32 + 1.0, 2.0, 3.0, 0.0]);
                    }
                    Ret::default()
                });
                e.register_double(POINTS_B, |e, a| {
                    for k in 0..a[2] {
                        store_vec(e, a[3] + 16 * k, [k as f32 + 10.0, 2.0, 3.0, 0.0]);
                    }
                    Ret::default()
                });
                let params = e.mem.alloc(0x40);
                e.mem.set_f32(params + 0xc, 1.0);
                e.mem.set_f32(params + 0x18, 1.0);
                e.mem.set_f32(params + 0x1c, 0.5);
                e.mem.set_f32(params + 0x28, 0.5);
                e.mem.set_f32(params + 0x2c, 2.0);
                let collision_input = e.mem.alloc(0x80);
                e.mem.set_f32(collision_input + 8, 0.1);
                e.mem.set_u32(collision_input + 0x60, params);
                let agent = e.mem.alloc(0x100);
                e.mem.set_u32(agent, bodies[0]);
                e.mem.set_u32(agent + 4, bodies[1]);
                e.mem.set_u32(agent + 0xc, collision_input);
                e.mem.set_u32(agent + 0x10, 0x7777);
                e.mem.set_f32(agent + 0x60, 0.5);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, 0x1000);
                e.mem.set_u32(output + 4, 0x4444);
                let vector = e.mem.alloc(0x10);
                store_vec(e, vector, [0.0, 0.0, 1.0, 0.25]);
                let direction = e.mem.alloc(0x10);
                store_vec(e, direction, [0.0, 0.0, 1.0 + case.word(0) as f32 * 0.25, 0.0]);
                let seen = e.mem.alloc(0x100);
                e.register_double(SEPARATING_NORMAL, move |e, a| {
                    let v = load_bits(e, vector);
                    store_bits(e, a[3], v);
                    Ret::default()
                });
                e.register_double(SET_ROTATED_DIR, move |e, a| {
                    let input = load_bits(e, a[2]);
                    store_bits(e, seen, input);
                    let v = load_bits(e, direction);
                    store_bits(e, a[0], v);
                    Ret::default()
                });
                e.register_double(MANIFOLD_CLEANUP, |_, _| Ret::default());
                e.register_double(TIME_OF_IMPACT, |_, _| Ret::default());
                e.register_double(MANIFOLD_FINISH, |_, _| Ret::default());
                e.register_double(PROCESS_NO_TIME_OF_IMPACT, move |e, a| {
                    for word in 0..3 {
                        e.mem
                            .set_u32(seen + 0x10 + 4 * word, e.mem.u32(a[3] + 4 * word));
                    }
                    e.mem.set_u32(seen + 0x20, e.mem.u32(a[0]));
                    e.mem.set_u32(seen + 0x24, e.mem.u32(e.mem.u32(a[0])));
                    Ret::default()
                });
                let entry=e.mem.alloc(0x10);let data=e.mem.alloc(0x40);let normal=e.mem.alloc(0x10);
                for (index, count) in [1u8, 2, 3].into_iter().enumerate() {
                    e.mem.set_u8(data + 0xc + index as u32, count);
                }

                args![agent, entry, data, normal, output].to_vec()
            })
            .goes_by_address(&[0x00d4_1930,0x00da_d640]).run()
            .assert_same();
    }
}
mod hkppredgskfagent_predictive_contacts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppredgskfagent_predictive_contacts;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CALC_SEPARATING_NORMAL: u32 = 0x00da_c020;

    const COLLIDE_CALC_TOI: u32 = 0x00db_60c0;

    const EXIT_AND_EXPORT_CACHE: u32 = 0x00da_9790;

    const HALF_F64: u32 = 0x0101_1588;

    const LERP_TRANSFORM: u32 = 0x00cf_1510;

    const MANIFOLD_CLEANUP: u32 = 0x00da_d640;

    const MANIFOLD_FINISH: u32 = 0x00da_e3a0;

    const POINTS_A: u32 = 0x0900_0200;

    const POINTS_B: u32 = 0x0900_0210;

    const PROCESS_NO_TIM: u32 = 0x00da_ccd0;

    const UNQUIET_NAN: u32 = 0x7f80_0001;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn pred_gskf_agent_process_collision() {
        Diff::new(entry!(
            0x00d4_2020,
            hkppredgskfagent_predictive_contacts::pred_gskf_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x0126_8000, 0x1000);
            e.mem.set_f64(HALF_F64, 0.5);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 3);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let rows_a = [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [10.0, 20.0, 30.0, 0.0],
            ];
            let rows_b = [
                [2.0, 0.0, 0.0, 0.0],
                [0.0, 2.0, 0.0, 0.0],
                [0.0, 0.0, 2.0, 0.0],
                [0.0; 4],
            ];
            let mut body = [0; 2];
            let mut shape = [0; 2];
            for index in 0..2 {
                let vtable = e.mem.alloc(0x80);
                e.mem.set_u32(vtable + 0x3c, [POINTS_A, POINTS_B][index]);
                shape[index] = e.mem.alloc(0x40);
                e.mem.set_u32(shape[index], vtable);
                let motion = e.mem.alloc(0x100);
                let rows = [rows_a, rows_b][index];
                for (row, v) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 16 * row as u32, v);
                }
                let (scale, weight, damping) = [(1.0, 2.0, 0.5), (0.5, 4.0, 0.25)][index];
                if index == 0 {
                    store_vec(e, motion + 0x50, [1.0, 0.0, 0.0, 0.0]);
                }
                e.mem.set_f32(motion + 0x5c, scale);
                e.mem.set_f32(motion + 0x9c, weight);
                e.mem.set_f32(motion + 0xa0, damping);
                body[index] = e.mem.alloc(0x20);
                e.mem.set_u32(body[index], shape[index]);
                e.mem.set_u32(body[index] + 4, 0xa4 + index as u32);
                e.mem.set_u32(body[index] + 8, motion);
            }
            e.register_double(POINTS_A, |e, a| {
                for k in 0..a[2] {
                    store_vec(e, a[3] + 16 * k, [k as f32 + 1.0, 2.0, 3.0, 0.0]);
                }
                Ret::default()
            });
            e.register_double(POINTS_B, |e, a| {
                for k in 0..a[2] {
                    store_vec(e, a[3] + 16 * k, [k as f32 + 10.0, 2.0, 3.0, 0.0]);
                }
                Ret::default()
            });
            let params = e.mem.alloc(0x40);
            e.mem.set_f32(params, 1.0);
            e.mem.set_f32(params + 0xc, 0.5);
            e.mem.set_f32(params + 0x18, 1.0);
            e.mem.set_f32(params + 0x1c, 0.5);
            e.mem.set_f32(params + 0x28, 2.0);
            e.mem.set_f32(params + 0x2c, 1.0);
            let input = e.mem.alloc(0x80);
            e.mem.set_f32(input + 8, 0.1);
            e.mem.set_f32(input + 0x50, 1.0);
            e.mem.set_f32(input + 0x54, 2.0);
            e.mem.set_f32(input + 0x58, 1.0);
            e.mem.set_u32(input + 0x60, params);
            let this = e.mem.alloc(0x80);
            e.mem.set_f32(this + 0x18, 1.0);
            e.mem.set_f32(this + 0x1c, 4.0);
            store_vec(e, this + 0x20, [2.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(this + 0x2c, 10.0);
            e.mem.set_u32(this + 8, 0x5555);
            e.mem.set_u8(this + 0x14, 2);
            e.mem.set_u8(this + 0x15, 1);
            e.mem.set_u8(this + 0x16, 0x31);
            e.mem.set_u8(this + 0x30, 2);
            e.mem.set_u8(this + 0x31, 1);
            let output = e.mem.alloc(0x40);
            e.mem.set_u32(output + 4, 0x4444);
            for address in [
                MANIFOLD_CLEANUP,
                COLLIDE_CALC_TOI,
                MANIFOLD_FINISH,
                PROCESS_NO_TIM,
                EXIT_AND_EXPORT_CACHE,
                LERP_TRANSFORM,
                CALC_SEPARATING_NORMAL,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.mem.set_f32(this + 0x18, 0.5 + case.word(0) as f32 * 0.25);
            e.mem.set_u32(input + 0x54, UNQUIET_NAN);

            args![this, body[0], body[1], input, output].to_vec()
        })
        .goes_by_address(&[0x00da_ccd0])
        .run()
        .assert_same();
    }
}
mod hkpprojectilegun_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkpprojectilegun_query;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const DEFAULT_RELOAD_TIME: u32 = 0x0101_7870;

    const ENTITY_FN_C9C140: u32 = 0x00c9_c140;

    const ENTITY_FN_C9C540: u32 = 0x00c9_c540;

    const FIRST_PERSON_GUN_CONSTRUCTOR: u32 = 0x00e4_6660;

    const FIRST_PERSON_GUN_COPY: u32 = 0x00e4_66a0;

    const FIRST_PERSON_GUN_DESTRUCTOR: u32 = 0x00e4_66e0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const TURN_EPSILON: u32 = 0x0107_18c0;

    const TURN_SCALE: u32 = 0x0107_2f80;

    const WORLD_ADD_ENTITY: u32 = 0x00c9_14d0;

    const WORLD_REMOVE_ENTITY: u32 = 0x00c9_1620;

    const ALLOCATOR_TABLE: u32 = 0x0900_0380;

    const GUN_TABLE: u32 = 0x0900_0300;

    const PROJECTILE_TABLE: u32 = 0x0900_0340;

    const SECOND_BASE_TABLE: u32 = 0x0900_03c0;

    const SLOT_AGE: u32 = 0x0900_010c;

    const SLOT_FIRE: u32 = 0x0900_0100;

    const SLOT_FIRST: u32 = 0x0900_0108;

    const SLOT_FREE: u32 = 0x0900_0110;

    const SLOT_SECOND: u32 = 0x0900_0114;

    const SLOT_STEP: u32 = 0x0900_0104;

    fn gun_with(e: &mut Engine, projectiles: &[(u8, f32)]) -> (u32, Vec<u32>) {
        let gun = e.mem.alloc(0x60);
        e.mem.set_u32(gun, GUN_TABLE);
        let array = e.mem.alloc(4 * projectiles.len().max(1) as u32);
        let mut list = vec![];
        for (index, (flags, age)) in projectiles.iter().enumerate() {
            let projectile = e.mem.alloc(0x30);
            e.mem.set_u32(projectile, PROJECTILE_TABLE);
            e.mem.set_u8(projectile + 0xc, *flags);
            e.mem.set_f32(projectile + 0x14, *age);
            e.mem.set_u32(array + 4 * index as u32, projectile);
            list.push(projectile);
        }
        e.mem.set_u32(gun + 0x2c, array);
        e.mem.set_u32(gun + 0x30, projectiles.len() as u32);
        (gun, list)
    }

    #[test]
    fn hkp_projectile_gun_fire_gun() {
        Diff::new(entry!(
            0x00e4_4bc0,
            hkpprojectilegun_query::hkp_projectile_gun_fire_gun(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (countdown, _fires) =
                [(1.0, false), (0.0, true), (-1.0, true), (f32::NAN, true)][0];

            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0107_1000,
                0x0107_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
            e.mem.set_f32(TURN_EPSILON, 1.0e-5);
            e.mem.set_f64(TURN_SCALE, -5.0);
            e.put_vtable(
                GUN_TABLE,
                &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
            );
            e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
            e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
            for address in [
                SLOT_FIRE,
                SLOT_STEP,
                SLOT_FIRST,
                SLOT_AGE,
                SLOT_FREE,
                SLOT_SECOND,
                REMOVE_REFERENCE,
                WORLD_ADD_ENTITY,
                WORLD_REMOVE_ENTITY,
                ENTITY_FN_C9C540,
                ENTITY_FN_C9C140,
                FIRST_PERSON_GUN_CONSTRUCTOR,
                FIRST_PERSON_GUN_COPY,
                FIRST_PERSON_GUN_DESTRUCTOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let (gun, _) = gun_with(e, &[]);
            e.mem.set_f32(gun + 0x24, 2.5 + case.word(0) as f32 * 0.25);
            e.mem.set_f32(gun + 0x28, countdown);
            args![gun, 7u32, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_projectile_gun_step_gun() {
        Diff::new(entry!(
            0x00e4_4be0,
            hkpprojectilegun_query::hkp_projectile_gun_step_gun(Ptr, f32, u32, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (countdown, _expected) = [(3.0, 2.5), (0.0, 0.0), (-1.0, -1.0)][0];

            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0107_1000,
                0x0107_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
            e.mem.set_f32(TURN_EPSILON, 1.0e-5);
            e.mem.set_f64(TURN_SCALE, -5.0);
            e.put_vtable(
                GUN_TABLE,
                &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
            );
            e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
            e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
            for address in [
                SLOT_FIRE,
                SLOT_STEP,
                SLOT_FIRST,
                SLOT_AGE,
                SLOT_FREE,
                SLOT_SECOND,
                REMOVE_REFERENCE,
                WORLD_ADD_ENTITY,
                WORLD_REMOVE_ENTITY,
                ENTITY_FN_C9C540,
                ENTITY_FN_C9C140,
                FIRST_PERSON_GUN_CONSTRUCTOR,
                FIRST_PERSON_GUN_COPY,
                FIRST_PERSON_GUN_DESTRUCTOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let (gun, _) = gun_with(e, &[]);
            e.mem.set_f32(gun + 0x28, countdown);
            args![
                gun,
                0.5f32 + case.word(0) as f32 * 0.25,
                1u32,
                2u32,
                3u32,
                4u32,
                5u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod scalar_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::scalar_havok;
    use engine_typed::havok::HAVOK;
    fn record(e: &mut Engine, word: u32) -> u32 {
        let p = e.mem.alloc(0x400);
        for i in 0..0x100 {
            e.mem.set_u32(p + i * 4, word);
        }
        p
    }

    #[test]
    fn point_to_plane_get_runtime_info() {
        Diff::new(entry!(
            0x00d8_4780,
            scalar_havok::point_to_plane_get_runtime_info(Ptr, u8, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
        .run()
        .assert_same();
    }

    #[test]
    fn pulley_get_runtime_info() {
        Diff::new(entry!(
            0x00de_ef60,
            scalar_havok::pulley_get_runtime_info(Ptr, u8, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
        .run()
        .assert_same();
    }
}
mod hkppointtopathconstraintdata_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::path_and_plane_constraints::hkppointtopathconstraintdata_vector;
    type Vec4 = [f32; 4];

    fn data_object(e: &mut Engine) -> u32 {
        e.mem.alloc(0xb0)
    }

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;

    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    const VECTOR_SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const SLOT_10: u32 = 0x0900_0510;

    const SLOT_14: u32 = 0x0900_0514;

    const SLOT_24: u32 = 0x0900_0524;

    fn path_object(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, double) in [
            (0x10, SLOT_10),
            (0x14, SLOT_14),
            (0x18, SLOT_18),
            (0x1c, SLOT_1C),
            (0x20, SLOT_20),
            (0x24, SLOT_24),
            (0x28, SLOT_28),
        ] {
            e.mem.set_u32(vtable + slot, double);
        }
        let path = e.mem.alloc(0x40);
        e.mem.set_u32(path, vtable);
        path
    }

    const SLOT_18: u32 = 0x0900_0518;

    const SLOT_1C: u32 = 0x0900_051c;

    const SLOT_20: u32 = 0x0900_0520;

    const SLOT_28: u32 = 0x0900_0528;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn point_to_path_set_in_world_space() {
        Diff::new(entry!(
            0x00de_e870,
            hkppointtopathconstraintdata_vector::point_to_path_set_in_world_space(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2240, 0x00c7_f690, 0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [0x0101_1000, 0x0101_7000, 0x0101_6000, 0x010c_4000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }

            e.register(ADD_REFERENCE, |_, _| Ret::default());
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());

            e.register(TRANSFORM_SET_MUL, |e, a| {
                for word in 0..16 {
                    let value = e.mem.u32(a[2] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            e.register(TRANSFORM_SET_MUL_INVERSE_MUL, |e, a| {
                for word in 0..16 {
                    let value = e.mem.u32(a[2] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            e.register(VECTOR_SET_TRANSFORMED_INVERSE_POS, |e, a| {
                store_vec(e, a[0], [1.0, 2.0, 3.0, 0.0]);
                Ret::default()
            });
            e.register(SLOT_10, |_, _| Ret {
                st0: 0.25,
                ..Ret::default()
            });
            e.register(SLOT_14, |e, a| {
                store_vec(e, a[2], [0.0, 1.0, 0.0, 0.0]);
                Ret::default()
            });
            e.register(SLOT_24, |e, a| {
                store_vec(e, a[2], [0.0, 0.0, 1.0, 0.0]);
                Ret::default()
            });
            let path = path_object(e);
            let data = data_object(e);
            e.mem.set_u32(data + 0x18, 0x4444);
            let path_transform = e.mem.alloc(0x40);
            for word in 0..16 {
                e.mem.set_f32(
                    path_transform + 4 * word,
                    100.0 + word as f32 + case.word(0) as f32,
                );
            }
            args![data, 0x1000u32, 0x2000u32, 0x3000u32, path, path_transform].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_body_space_setter_stores_the_path_and_the_pivots() {
        Diff::new(entry!(0x00de_ea00, hkppointtopathconstraintdata_vector::the_body_space_setter_stores_the_path_and_the_pivots(Ptr, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                for page in [0x0101_1000, 0x0101_7000, 0x0101_6000, 0x010c_4000] {
                    e.map(page, 0x1000);
                }
                e.mem.set_f32(0x0101_1d78, 0.0);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(0x0101_6248, 0.5);
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }

                e.register(ADD_REFERENCE, |_, _| Ret::default());
                e.register(REMOVE_REFERENCE, |_, _| Ret::default());
                let data = data_object(e);
                e.mem.set_u32(data + 0x18, 0x4444);
                let pivot_a = e.mem.alloc(0x10);
                store_vec(e, pivot_a, [1.0, 2.0, 3.0, 4.0]);
                let pivot_b = e.mem.alloc(0x10);
                store_vec(e, pivot_b, [5.0, 6.0, 7.0, 8.0 + case.word(0) as f32 * 0.25]);
                args![data, pivot_a, pivot_b, 0x5555u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
