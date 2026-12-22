//! Differential fixtures for Havok matrix and memory ops.
use engine as _;
const HAVOK_WORDS: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

mod hkmathutil_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmathutil_callback;
    use engine_typed::havok::matrix_and_memory_ops::HkMathUtilDecomposition;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCALED: [Vec4; 4] = [
        [2.0, 0.0, 0.0, 0.0],
        [0.0, 3.0, 0.0, 0.0],
        [0.0, 0.0, 4.0, 0.0],
        [5.0, 6.0, 7.0, 1.0],
    ];

    const THREE_F32: u32 = 0x0101_7718;

    const ABS_MASK: u32 = 0x0101_7d10;

    const EPSILON: u32 = 0x0104_da4c;

    const IDENTITY_COLUMNS: u32 = 0x0126_a3e0;

    const MATRIX3_ADD: u32 = 0x00cd_5140;

    const MATRIX3_INVERT: u32 = 0x00cd_4f10;

    const MATRIX3_IS_APPROXIMATELY_EQUAL: u32 = 0x00cd_4e00;

    const MATRIX3_SET_MUL_SCALAR: u32 = 0x00cd_4d40;

    const MATRIX3_TRANSPOSE: u32 = 0x00cd_4b60;

    const MATRIX4_CLOSE: u32 = 0x00de_8f10;

    const MATRIX4_COPY: u32 = 0x00de_9080;

    const MATRIX4_SET_MUL: u32 = 0x00de_8da0;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONE: u32 = 0x0101_2068;

    const QUATERNION_SET: u32 = 0x00cb_26e0;

    const QUATERNION_STEP: u32 = 0x0056_11c0;

    const ROTATION_SET_FROM_QUATERNION: u32 = 0x00cb_2d90;

    const SET_4X4_COLUMN_MAJOR: u32 = 0x00cb_20b0;

    const TOLERANCE: u32 = 0x0101_7d00;

    const TRANSFORM_SET_INVERSE: u32 = 0x00cb_21e0;

    const IDENTITY: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];

    #[derive(Default)]
    struct Log {
        quaternion_input: Vec<[Vec4; 3]>,
        rotation_from: Vec<(u32, Vec4)>,
        inverse_scale: Vec<[Vec4; 4]>,
        set_mul_calls: usize,
        equal_calls: usize,
    }

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    fn copy_four(e: &mut Engine, from: u32, to: u32) {
        for column in 0..4 {
            copy_vec(e, from + 0x10 * column, to + 0x10 * column);
        }
    }

    fn setup(scale: [f32; 3]) -> Setup {
        Setup {
            scale,
            skew: 0.0,
            equal_from: 1,
            shrink: 1.0,
        }
    }

    struct Setup {
        scale: [f32; 3],
        skew: f32,
        equal_from: usize,
        shrink: f32,
    }

    pub(crate) fn copy_vec(e: &mut Engine, from: u32, to: u32) {
        for lane in 0..4 {
            let word = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(to + 4 * lane, word);
        }
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    #[test]
    fn hk_math_util_decompose_4x4_col_transform() {
        Diff::new(entry!(
            0x00d7_2e90,
            hkmathutil_callback::hk_math_util_decompose_4x4_col_transform(
                u32,
                Ptr<HkMathUtilDecomposition>,
            )
        ))
        .goes_by_address(&[
            0x00cb_20b0,
            0x00de_9080,
            0x00de_8f10,
            0x00cd_4f10,
            0x00cd_4b60,
            0x00cd_5140,
            0x00cd_4d40,
            0x00cd_4e00,
            0x00cb_26e0,
            0x0056_11c0,
            0x00cb_2d90,
            0x00cb_21e0,
            0x00de_8da0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let columns: [Vec4; 4] = SCALED;
            let setup: Setup = setup([2.0, 3.0, 4.0]);
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, 1.192_092_9e-7f32);
            e.set_global(TOLERANCE, 0.001f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            for lane in 0..4 {
                e.set_global(ABS_MASK + 4 * lane, 0x7fff_ffffu32);
            }
            for (column, value) in IDENTITY.into_iter().enumerate() {
                store_vec(e, IDENTITY_COLUMNS + 0x10 * column as u32, value);
            }
            let log = Rc::new(RefCell::new(Log::default()));
            let out = aligned(e, 0x100);
            let matrix = aligned(e, 0x40);
            for (index, column) in columns.into_iter().enumerate() {
                store_vec(e, matrix + 0x10 * index as u32, column);
            }
            e.register(SET_4X4_COLUMN_MAJOR, |e, a| {
                copy_four(e, a[1], a[0]);
                Ret::default()
            });
            e.register(MATRIX4_COPY, |e, a| {
                copy_four(e, a[1], a[0]);
                Ret::default()
            });
            e.register(MATRIX4_CLOSE, |e, a| {
                e.mem.set_u32(a[0] + 0x2c, 0);
                e.mem.set_u32(a[0] + 0x1c, 0);
                e.mem.set_u32(a[0] + 0xc, 0);
                e.mem.set_f32(a[0] + 0x3c, 1.0);
                Ret::default()
            });
            let shrink = setup.shrink;
            e.register_double(MATRIX3_INVERT, move |e, a| {
                for column in 0..3 {
                    let v = load_vec(e, a[0] + 0x10 * column);
                    store_vec(e, a[0] + 0x10 * column, v.map(|x| x * shrink));
                }
                Ret::default()
            });
            e.register(MATRIX3_TRANSPOSE, |_, _| Ret::default());
            e.register(MATRIX3_ADD, |e, a| {
                for column in 0..3 {
                    let sum = zip_with(
                        load_vec(e, a[0] + 0x10 * column),
                        load_vec(e, a[1] + 0x10 * column),
                        |x, y| x + y,
                    );
                    store_vec(e, a[0] + 0x10 * column, sum);
                }
                Ret::default()
            });
            let counted = Rc::clone(&log);
            e.register_double(MATRIX3_SET_MUL_SCALAR, move |e, a| {
                counted.borrow_mut().set_mul_calls += 1;
                let scalar = e.mem.f32(a[1]);
                for column in 0..3 {
                    let v = load_vec(e, a[2] + 0x10 * column);
                    store_vec(e, a[0] + 0x10 * column, v.map(|x| scalar * x));
                }
                Ret::default()
            });
            let calls = Rc::new(Cell::new(0usize));
            let compared = Rc::clone(&log);
            let equal_from = setup.equal_from;
            e.register_double(MATRIX3_IS_APPROXIMATELY_EQUAL, move |e, a| {
                compared.borrow_mut().equal_calls += 1;
                calls.set(calls.get() + 1);
                e.mem.set_u8(a[1], u8::from(calls.get() >= equal_from));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(QUATERNION_SET, move |e, a| {
                let input: [Vec4; 3] = std::array::from_fn(|c| load_vec(e, a[1] + 0x10 * c as u32));
                seen.borrow_mut().quaternion_input.push(input);
                store_vec(e, a[0], [1.0, 2.0, 3.0, 4.0]);
                Ret::default()
            });
            e.register(QUATERNION_STEP, |_, _| Ret::default());
            let rotated = Rc::clone(&log);
            e.register_double(ROTATION_SET_FROM_QUATERNION, move |e, a| {
                let q = load_vec(e, a[1]);
                rotated.borrow_mut().rotation_from.push((a[0], q));
                Ret::default()
            });
            e.register(TRANSFORM_SET_INVERSE, |_, _| Ret::default());
            let scaled = Rc::clone(&log);
            let (scale, skew) = (setup.scale, setup.skew);
            e.register_double(MATRIX4_SET_MUL, move |e, a| {
                if a[0] == out + 0x40 {
                    let diagonal = [
                        [scale[0], 0.0, 0.0, 0.0],
                        [0.0, scale[1], 0.0, 0.0],
                        [0.0, 0.0, scale[2], 0.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ];
                    for (column, value) in diagonal.into_iter().enumerate() {
                        store_vec(e, a[0] + 0x10 * column as u32, value);
                    }
                } else {
                    assert_eq!(a[0], out + 0x80);
                    assert_eq!(a[2], out + 0x40);
                    let inverse: [Vec4; 4] =
                        std::array::from_fn(|c| load_vec(e, a[1] + 0x10 * c as u32));
                    scaled.borrow_mut().inverse_scale.push(inverse);
                    let mut skewed = IDENTITY;
                    skewed[1][0] += skew;
                    for (column, value) in skewed.into_iter().enumerate() {
                        store_vec(e, a[0] + 0x10 * column as u32, value);
                    }
                }
                Ret::default()
            });

            e.mem.set_f32(matrix, 1.0 + case.word(0) as f32);
            args![matrix, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmathtypes_computation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmathtypes_computation;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_math_hk_floor_to_int() {
        Diff::new(
            entry!(0x00cb_fe20, hkmathtypes_computation::hk_math_hk_floor_to_int(f32) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|_, case| args![-3.75f32 + case.word(0) as f32].to_vec())
        .run()
        .assert_same();
    }

    #[test]
    fn hk_math_hk_float_to_int() {
        Diff::new(
            entry!(0x00cb_fef0, hkmathtypes_computation::hk_math_hk_float_to_int(f32) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|_, case| args![-3.75f32 + case.word(0) as f32].to_vec())
        .run()
        .assert_same();
    }

    #[test]
    fn hk_math_atan2f_approximation() {
        Diff::new(entry!(
            0x00cb_ff80,
            hkmathtypes_computation::hk_math_atan2f_approximation(f32, f32) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .control_words(crate::HAVOK_WORDS)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(0x0103_0f38, 100.0f64);
            e.set_global(0x0101_ff40, 1000.0f64);
            let (y, x) = [
                (-1.0_f32, -2.0_f32),
                (-1.0, -1.0),
                (0.37, 1.13),
                (-1.71, 0.43),
                (1.19, -0.83),
                (-0.41, -1.07),
            ][case.word(0) as usize];
            if case.word(0) >= 2 {
                e.set_global(0x010c_9300, 0.03125_f64);
                e.set_global(0x010c_92f8, 0.273_f64);
                e.set_global(0x010c_92f0, 0.071_f64);
                e.set_global(0x0103_0f38, std::f64::consts::FRAC_PI_2);
                e.set_global(0x0101_ff40, std::f64::consts::PI);
            }
            args![y, x].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmap_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmap_dispatch;
    use engine_typed::havok::matrix_and_memory_ops::HkMapBase;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn hash(key_low: u32) -> u32 {
        (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
    }

    const HASH_MULTIPLIER: u32 = 0x9e37_79b1;

    fn allocator(e: &mut Engine) -> (Ptr, AllocatorLog) {
        let log: AllocatorLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        let allocate_log = Rc::clone(&log);
        e.register_double(0x0900_0004, move |e, a| {
            allocate_log.borrow_mut().push((4, a[1], 0));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let free_log = Rc::clone(&log);
        e.register_double(0x0900_0008, move |_, a| {
            free_log.borrow_mut().push((8, a[1], a[2]));
            Ret::default()
        });
        (Ptr::new(object), log)
    }

    fn buffer_map(e: &mut Engine, slots: u32) -> Ptr<HkMapBase> {
        let this = e.new_object::<HkMapBase>();
        let storage = e.mem.alloc(slots * 16);
        e.call(0x00cb_1b80, &args![this, storage, slots * 16]);
        this
    }

    fn find(e: &mut Engine, map: Ptr<HkMapBase>, key: (u32, u32)) -> u32 {
        e.call(0x00cb_1c60, &args![map, key.0, key.1]).u32()
    }

    fn insert(e: &mut Engine, map: Ptr<HkMapBase>, alloc: Ptr, key: (u32, u32), value: (u32, u32)) {
        e.call(
            0x00cb_1bc0,
            &args![map, alloc, key.0, key.1, value.0, value.1],
        );
    }

    fn keys_with_home(mask: u32, home: u32, n: usize) -> Vec<u32> {
        (0u32..)
            .map(|k| k << 4)
            .filter(|&key| hash(key) & mask == home)
            .take(n)
            .collect()
    }

    type AllocatorLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;

    #[test]
    fn remove_moves_displaced_elements_back() {
        Diff::new(entry!(
            0x00cb_1d20,
            hkmap_dispatch::remove_moves_displaced_elements_back(Ptr<HkMapBase>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (alloc, _) = allocator(e);
            let map = buffer_map(e, 16);

            let same = keys_with_home(15, 5, 3);
            let other = keys_with_home(15, 6, 1)[0];
            for (i, key) in same.iter().enumerate() {
                insert(e, map, alloc, (*key, 0), (i as u32 + 10, 0));
            }
            insert(e, map, alloc, (other, 0), (99, 0));
            assert_eq!(find(e, map, (other, 0)), 8);
            args![map, 5u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmatrix3_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmatrix3_dispatch;
    use engine_typed::havok::HAVOK;
    pub(super) fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }

    type Lanes = [f32; 4];

    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }

    const ABS_MASK: u32 = 0x0101_7d10;

    const DETERMINANT_FLOOR_F32: u32 = 0x010c_b414;

    const DETERMINANT_FLOOR_F64: u32 = 0x010c_b418;

    const NEGATIVE_ZERO_F32: u32 = 0x010c_4990;

    const ONE_F32: u32 = 0x0101_2068;

    const ONE_F64: u32 = 0x0101_2070;

    fn setup_constants(e: &mut Engine) {
        setup_mask(e);
        e.mem.set_u32(NEGATIVE_ZERO_F32, 0x8000_0000);
        e.mem.set_f32(ONE_F32, 1.0);
        e.mem.set_f64(ONE_F64, 1.0);
        e.mem.set_u32(DETERMINANT_FLOOR_F32, 0x1d00_0000);
        e.mem.set_u64(DETERMINANT_FLOOR_F64, 0x3ba0_0000_0000_0000);
    }

    fn setup_mask(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
    }

    #[test]
    fn hk_matrix3_invert_symmetric() {
        Diff::new(entry!(
            0x00cd_5050,
            hkmatrix3_dispatch::hk_matrix3_invert_symmetric(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .control_words(crate::HAVOK_WORDS)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            setup_constants(e);
            let columns = [
                [2.0, 1.0, 0.0],
                [1.0, 2.0, 0.0],
                [0.0, 0.0, [3.0, 4.0, 1.17][case.word(0) as usize]],
            ];
            let m = matrix(e, columns);
            args![m].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn jacobi_rotation_of_a_nonzero_element() {
        Diff::new(entry!(
            0x00cd_5270,
            hkmatrix3_dispatch::jacobi_rotation_of_a_nonzero_element(u32, u32, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .goes_by_address(&[0x00ed_2808, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
        .allow_nan_payloads()
        .control_words(crate::HAVOK_WORDS)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            setup_constants(e);

            let (a, b) =
                [(3.0, 1.0), (3.0, 1.0), (1.37, 0.61), (-0.29, 1.13)][case.word(0) as usize];
            let m = matrix(e, [[a, b, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
            let out = e.mem.alloc(16);
            args![u32::from(case.word(0) == 1), 1u32, m, out].to_vec()
        })
        .goes_by_address(&[0x00ec_6040])
        .run()
        .assert_same();
    }

    #[test]
    fn rotation_matrix_from_a_record() {
        Diff::new(entry!(
            0x00cd_54d0,
            hkmatrix3_dispatch::rotation_matrix_from_a_record(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let record = e.mem.alloc(16);
            e.mem.set_f32(record, 0.8);
            e.mem.set_f32(record + 4, 0.6);
            e.mem.set_u32(record + 8, 0);
            e.mem.set_u32(record + 0xc, 1);
            let out = matrix(e, [[7.0 + case.word(0) as f32; 3]; 3]);
            args![record, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_matrix3_set_mul_ov2() {
        Diff::new(entry!(
            0x00cd_55b0,
            hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let a = matrix(e, [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]]);
            let b = matrix(
                e,
                [
                    [1.0, 2.0, 3.0],
                    [4.0 + case.word(0) as f32, 5.0, 6.0],
                    [7.0, 8.0, 9.0],
                ],
            );
            let dest = e.mem.alloc(0x30);
            args![dest, a, b].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmemorymeshshape_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmemorymeshshape_dispatch;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RELEASE_OBJECT: u32 = 0x00c9_05b0;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    fn shape(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x40);
        let sections = e.mem.alloc(0x40);
        for (i, (first, second)) in [(0x1000u32, 0x1001u32), (0, 0x1003)]
            .into_iter()
            .enumerate()
        {
            let section = sections + 0x20 * i as u32;
            e.mem.set_u32(section, first);
            e.mem.set_u32(section + 4, second);
            e.mem.set_u8(section + 8, 3);
            e.mem.set_u32(section + 0xc, 5 + i as u32);
            e.mem.set_u8(section + 0x10, 1);
            e.mem.set_u32(section + 0x14, 0x2000 + i as u32);
            e.mem.set_u32(section + 0x18, 0x3000 + i as u32);
            e.mem.set_u32(section + 0x1c, 0x4000 + i as u32);
        }
        e.mem.set_u32(this + 8, sections);
        e.mem.set_u32(this + 0xc, 2);
        e.mem.set_u32(this + 0x10, 4);
        let indices16 = e.mem.alloc(16);
        e.mem.set_u32(this + 0x14, indices16);
        e.mem.set_u32(this + 0x18, 6);
        e.mem.set_u32(this + 0x1c, 8);
        let indices32 = e.mem.alloc(32);
        e.mem.set_u32(this + 0x20, indices32);
        e.mem.set_u32(this + 0x24, 3);
        e.mem.set_u32(this + 0x28, 0x10);
        this
    }

    #[test]
    fn hk_memory_mesh_shape_destructor() {
        Diff::new(entry!(
            0x00e4_a460,
            hkmemorymeshshape_dispatch::hk_memory_mesh_shape_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = shape(e);
            e.put_vtable(0x4400_0000, &[0, 0, 0, 0, 0x4500_0010]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, 0x4400_0000);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(0x4500_0010, |_, _| Ret::default());
            e.register(RELEASE_OBJECT, |_, _| Ret::default());
            e.register(STRING_PTR_DESTRUCTOR, |_, _| Ret::default());
            let _indices32 = e.mem.u32(this + 0x20);
            let _sections = e.mem.u32(this + 8);

            e.mem.set_u32(this + 0x1c, 0x8000_0008 + case.word(0));

            args![this].to_vec()
        })
        .goes_by_address(&[0x00cb_0c00])
        .run()
        .assert_same();
    }
}
mod hkmap_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmap_geometry;
    use engine_typed::havok::matrix_and_memory_ops::HkMapBase;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_map_base_insert() {
        Diff::new(entry!(
            0x00cb_1bc0,
            hkmap_geometry::hk_map_base_insert(Ptr<HkMapBase>, Ptr, u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let map = Ptr::<HkMapBase>::new(e.mem.alloc(0xc));
            let storage = e.mem.alloc(8 * 16);
            e.call(0x00cb_1b80, &args![map, storage, 8 * 16u32]);
            let allocator = e.mem.alloc(16);
            let (key, value) = ((1u32, 2u32), (3u32, 4u32));
            args![
                map,
                allocator,
                key.0,
                key.1,
                value.0 + case.word(0),
                value.1
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmap_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmap_group;
    use engine_typed::havok::matrix_and_memory_ops::HkMapBase;
    use engine_typed::havok::HAVOK;
    const ALLOC: u32 = 0x0900_6001;

    const ALLOCATOR_VTABLE: u32 = 0x0128_5000;

    const FREE: u32 = 0x0900_6002;

    fn map(e: &mut Engine, slots: u32) -> (Ptr<HkMapBase>, u32) {
        let map = Ptr::<HkMapBase>::new(e.mem.alloc(0xc));
        let storage = e.mem.alloc(slots * 8);
        let answer = e.call(0x00cb_1830, &args![map, storage, slots * 8]).u32();
        assert_eq!(answer, map.addr());
        (map, storage)
    }

    fn hash(key_low: u32) -> u32 {
        (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
    }

    const HASH_MULTIPLIER: u32 = 0x9e37_79b1;

    fn insert(e: &mut Engine, map: Ptr<HkMapBase>, allocator: Ptr, key: u32, value: u32) {
        e.call(0x00cb_1870, &args![map, allocator, key, value]);
    }

    fn map64(e: &mut Engine, allocator: Ptr) -> Ptr<HkMapBase> {
        let map = Ptr::<HkMapBase>::new(e.mem.alloc(0xc));
        let storage = e.mem.alloc(8 * 16);
        e.call(0x00cb_1b80, &args![map, storage, 8 * 16u32]);
        for (key, value) in [((1u32, 2u32), (3u32, 4u32)), ((5, 6), (7, 8))] {
            e.call(
                0x00cb_1bc0,
                &args![map, allocator, key.0, key.1, value.0, value.1],
            );
        }
        map
    }

    #[test]
    fn size_helpers() {
        Diff::new(entry!(0x00cb_17f0, hkmap_group::size_helpers(i32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
                e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(FREE, |e, a| {
                    e.mem.free(a[1]);
                    Ret::default()
                });
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

                let (map, _) = map(e, 16);
                assert_eq!(e.call(0x00cb_17e0, &args![map]).u32(), 128);
                args![16u32 << case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_map_base_u32_construct() {
        Diff::new(entry!(
            0x00cb_1830,
            hkmap_group::hk_map_base_u32_construct(Ptr<HkMapBase>, u32, u32) -> Ptr<HkMapBase>
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let map = Ptr::<HkMapBase>::new(e.mem.alloc(0xc));
            let storage = e.mem.alloc(64);
            e.mem.write(storage, &[0x5a; 64]);
            args![map, storage, 64u32 >> case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_find_key() {
        Diff::new(entry!(
            0x00cb_18f0,
            hkmap_group::hk_map_base_u32_find_key(Ptr<HkMapBase>, u32) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);

            for (i, key) in [0x100u32, 0x101, 0x102].into_iter().enumerate() {
                insert(e, map, allocator, key, 10 + i as u32);
            }
            let _home = hash(0x100) & 7;
            args![map, 0x101u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_get_with_default() {
        Diff::new(entry!(
            0x00cb_1930,
            hkmap_group::hk_map_base_u32_get_with_default(Ptr<HkMapBase>, u32, u32) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);

            for (i, key) in [0x100u32, 0x101, 0x102].into_iter().enumerate() {
                insert(e, map, allocator, key, 10 + i as u32);
            }
            let home = hash(0x100) & 7;
            let found: Vec<u32> = [0x100u32, 0x101, 0x102]
                .iter()
                .map(|key| e.call(0x00cb_18f0, &args![map, *key]).u32())
                .collect();
            assert_eq!(found, vec![home, (home + 1) & 7, (home + 2) & 7]);

            assert_eq!(e.call(0x00cb_18f0, &args![map, 0x103u32]).u32(), 8);

            insert(e, map, allocator, 0x101, 99);
            assert_eq!(e.get(map, HkMapBase::m_numElems) & 0x7fff_ffff, 3);
            args![map, 0x101u32, 7u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_remove() {
        Diff::new(entry!(
            0x00cb_19b0,
            hkmap_group::hk_map_base_u32_remove(Ptr<HkMapBase>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);
            let (a, b, c) = (0x100u32, 0x101, 0x102);
            for (i, key) in [a, b, c].into_iter().enumerate() {
                insert(e, map, allocator, key, 1 + i as u32 + case.word(0));
            }
            let _home = hash(a) & 7;

            let slot = e.call(0x00cb_18f0, &args![map, b]).u32();
            args![map, slot].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clear_empties_the_slots_and_keeps_the_ownership_flag() {
        Diff::new(entry!(
            0x00cb_1a60,
            hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(Ptr<HkMapBase>)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);
            insert(e, map, allocator, 0x100, 5 + case.word(0));
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u64_get_with_default() {
        Diff::new(entry!(
            0x00cb_1cb0,
            hkmap_group::hk_map_base_u64_get_with_default(
                Ptr<HkMapBase>,
                u32,
                u32,
                u32,
                u32,
            ) -> u64
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let map = map64(e, allocator);
            args![map, 1u32, 2u32, 0xaau32 + case.word(0), 0xbbu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_find_or_insert_key() {
        Diff::new(entry!(
            0x00cb_1f40,
            hkmap_group::hk_map_base_u32_find_or_insert_key(Ptr<HkMapBase>, Ptr, u32, u32) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::<()>::new(allocator);
            let (map, _) = map(e, 8);
            args![map, allocator, 0x100u32, 1u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_reserve() {
        Diff::new(entry!(
            0x00cb_1fe0,
            hkmap_group::hk_map_base_u32_reserve(Ptr<HkMapBase>, Ptr, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);
            insert(e, map, allocator, 0x100, 5);
            insert(e, map, allocator, 0x110, 6);
            args![map, allocator, 10u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u64_reserve() {
        Diff::new(entry!(
            0x00cb_2030,
            hkmap_group::hk_map_base_u64_reserve(Ptr<HkMapBase>, Ptr, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let map = map64(e, allocator);
            assert_eq!(e.call(0x00cb_2000, &args![map, 1u32, 3u32]).u32(), 1);
            assert_eq!(e.call(0x00cb_2000, &args![map, 1u32, 2u32]).u32(), 0);
            assert_eq!(e.get(map, HkMapBase::m_numElems) & 0x7fff_ffff, 1);
            let gone = e
                .call(0x00cb_1cb0, &args![map, 1u32, 2u32, 0u32, 0u32])
                .u64();
            assert_eq!(gone, 0);
            args![map, allocator, 10u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmap_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmap_link;
    use engine_typed::havok::matrix_and_memory_ops::HkMapBase;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn allocator(e: &mut Engine) -> (Ptr, AllocatorLog) {
        let log: AllocatorLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        let allocate_log = Rc::clone(&log);
        e.register_double(0x0900_0004, move |e, a| {
            allocate_log.borrow_mut().push((4, a[1], 0));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let free_log = Rc::clone(&log);
        e.register_double(0x0900_0008, move |_, a| {
            free_log.borrow_mut().push((8, a[1], a[2]));
            Ret::default()
        });
        (Ptr::new(object), log)
    }

    fn buffer_map(e: &mut Engine, slots: u32) -> Ptr<HkMapBase> {
        let this = e.new_object::<HkMapBase>();
        let storage = e.mem.alloc(slots * 16);
        e.call(0x00cb_1b80, &args![this, storage, slots * 16]);
        this
    }

    fn insert(e: &mut Engine, map: Ptr<HkMapBase>, alloc: Ptr, key: (u32, u32), value: (u32, u32)) {
        e.call(
            0x00cb_1bc0,
            &args![map, alloc, key.0, key.1, value.0, value.1],
        );
    }

    type AllocatorLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;

    #[test]
    fn hk_map_base_resize_table() {
        Diff::new(entry!(
            0x00cb_1e70,
            hkmap_link::hk_map_base_resize_table(Ptr<HkMapBase>, Ptr, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (alloc, _log) = allocator(e);
            let map = buffer_map(e, 8);
            insert(e, map, alloc, (0x10, 0), (1, 0));

            e.set(map, HkMapBase::m_numElems, 1);
            let _old = e.get(map, HkMapBase::m_elem);
            args![map, alloc, 3i32 + case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmatrix3_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmatrix3_link;
    use engine_typed::havok::HAVOK;
    const ABS_MASK: u32 = 0x0101_7d10;

    const DETERMINANT_FLOOR_F32: u32 = 0x010c_b414;

    const DETERMINANT_FLOOR_F64: u32 = 0x010c_b418;

    const NEGATIVE_ZERO_F32: u32 = 0x010c_4990;

    const ONE_F32: u32 = 0x0101_2068;

    const ONE_F64: u32 = 0x0101_2070;

    use super::hkmatrix3_dispatch::store_lanes;

    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }

    fn setup_constants(e: &mut Engine) {
        setup_mask(e);
        e.mem.set_u32(NEGATIVE_ZERO_F32, 0x8000_0000);
        e.mem.set_f32(ONE_F32, 1.0);
        e.mem.set_f64(ONE_F64, 1.0);
        e.mem.set_u32(DETERMINANT_FLOOR_F32, 0x1d00_0000);
        e.mem.set_u64(DETERMINANT_FLOOR_F64, 0x3ba0_0000_0000_0000);
    }

    fn setup_mask(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
    }

    #[test]
    fn diagonalising_a_symmetric_matrix() {
        Diff::new(entry!(0x00cd_56c0, hkmatrix3_link::diagonalising_a_symmetric_matrix(Ptr, Ptr, Ptr, i32, f32) -> u32)).family(&HAVOK).goes_by_address(&[0x00ed_2808,0x00ed_2795,0x00ed_5ae4,0x00ed_5abb]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        setup_constants(e);
        let columns = [[2.0, 1.0, 0.0], [1.0, 2.0, 0.0], [0.0, 0.0, 3.0]];
        let this = matrix(e, columns);
        let vectors = e.mem.alloc(0x30);
        let values = e.mem.alloc(16);
args![this, vectors, values, 20i32-case.word(0) as i32, 1e-6f32].to_vec()
}).goes_by_address(&[0x00ec_6040])
.run().assert_same();
    }
}
mod hkmap_map_storage {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmap_map_storage;
    use engine_typed::havok::matrix_and_memory_ops::HkMapBase;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_map_base_u32_insert() {
        Diff::new(entry!(
            0x00cb_1870,
            hkmap_map_storage::hk_map_base_u32_insert(Ptr<HkMapBase>, Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let map = e.mem.alloc(12);
            let slots = e.mem.alloc(128);
            e.mem.set_u32(map, slots);
            e.mem.set_u32(map + 4, 0x8000_0001);
            e.mem.set_u32(map + 8, 7);
            for i in 0..32u32 {
                e.mem.set_u32(slots + 4 * i, u32::MAX);
            }
            e.mem.set_u32(slots, 1);
            e.mem.set_u32(slots + 4, 0x1234);
            let allocator = e.mem.alloc(4);
            let table = e.mem.alloc(16);
            e.mem.set_u32(allocator, table);
            e.mem.set_u32(table + 4, 0x0800_0010);
            e.register_double(0x0800_0010, |e, a| e.mem.alloc(a[1]).into_ret());
            args![map, allocator, 2u32, 0x3456u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_resize_table() {
        Diff::new(entry!(
            0x00cb_1ac0,
            hkmap_map_storage::hk_map_base_u32_resize_table(Ptr<HkMapBase>, Ptr, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let map = e.mem.alloc(12);
            let slots = e.mem.alloc(128);
            e.mem.set_u32(map, slots);
            e.mem.set_u32(map + 4, 0x8000_0001);
            e.mem.set_u32(map + 8, 7);
            for i in 0..32u32 {
                e.mem.set_u32(slots + 4 * i, u32::MAX);
            }
            e.mem.set_u32(slots, 1);
            e.mem.set_u32(slots + 4, 0x1234);
            let allocator = e.mem.alloc(4);
            let table = e.mem.alloc(16);
            e.mem.set_u32(allocator, table);
            e.mem.set_u32(table + 4, 0x0800_0010);
            e.register_double(0x0800_0010, |e, a| e.mem.alloc(a[1]).into_ret());
            args![map, allocator, 16i32 << case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmatrix3_numeric {
    use super::hkmatrix3_dispatch::store_lanes;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmatrix3_numeric;
    use engine_typed::havok::HAVOK;

    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }

    #[test]
    fn largest_element_above_the_diagonal() {
        Diff::new(entry!(
            0x00cd_5400,
            hkmatrix3_numeric::largest_element_above_the_diagonal(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let m = matrix(e, [[0.0, 100.0, 0.0], [1.0, 0.0, 0.0], [-5.0, 2.0, 0.0]]);
            let (column, row) = (e.mem.alloc(4), e.mem.alloc(4));
            e.mem.set_u32(column, 0xaaaa);
            e.mem.set_u32(row, 0xbbbb + case.word(0));
            args![m, column, row].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmemoryallocator_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmemoryallocator_object;
    const MEM_COPY: u32 = 0x00d2_caa0;

    const ALLOC: u32 = 0x0900_4001;

    const BUF_ALLOC: u32 = 0x0900_4003;

    const BUF_FREE: u32 = 0x0900_4004;

    const CAN_ALLOC_TOTAL: u32 = 0x0900_4005;

    const FREE: u32 = 0x0900_4002;

    const VTABLE: u32 = 0x0128_3000;

    #[test]
    fn hk_memory_allocator_block_alloc_batch() {
        Diff::new(entry!(
            0x00cb_f1e0,
            hkmemoryallocator_object::hk_memory_allocator_block_alloc_batch(Ptr, Ptr, i32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0,
                    ALLOC,
                    FREE,
                    BUF_ALLOC,
                    BUF_FREE,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOC_TOTAL,
                ],
            );
            e.register(ALLOC, |e, _| {
                let next = e.mem.u32(0x0127_0000) + 0x1000;
                e.mem.set_u32(0x0127_0000, next);
                next.into_ret()
            });
            e.register(FREE, |_, _| Ret::default());
            e.register(BUF_ALLOC, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.set_u32(a[1], bytes + 8);
                0x7000u32.into_ret()
            });
            e.register(BUF_FREE, |_, _| Ret::default());
            e.register(CAN_ALLOC_TOTAL, |_, a| (a[1] + 1).into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, VTABLE);

            let blocks = e.mem.alloc(16);
            args![object, blocks, 3u32 - case.word(0), 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_memory_allocator_block_free_batch() {
        Diff::new(entry!(
            0x00cb_f220,
            hkmemoryallocator_object::hk_memory_allocator_block_free_batch(Ptr, Ptr, i32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0,
                    ALLOC,
                    FREE,
                    BUF_ALLOC,
                    BUF_FREE,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOC_TOTAL,
                ],
            );
            e.register(ALLOC, |e, _| {
                let next = e.mem.u32(0x0127_0000) + 0x1000;
                e.mem.set_u32(0x0127_0000, next);
                next.into_ret()
            });
            e.register(FREE, |_, _| Ret::default());
            e.register(BUF_ALLOC, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.set_u32(a[1], bytes + 8);
                0x7000u32.into_ret()
            });
            e.register(BUF_FREE, |_, _| Ret::default());
            e.register(CAN_ALLOC_TOTAL, |_, a| (a[1] + 1).into_ret());
            e.register(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, VTABLE);

            let blocks = e.mem.alloc(16);
            for (i, block) in [0x1000u32, 0, 0x3000].into_iter().enumerate() {
                e.mem.set_u32(blocks + 4 * i as u32, block);
            }
            args![object, blocks, 3u32 - case.word(0), 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmemorymeshshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmemorymeshshape_object;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;

    fn install_collector(e: &mut Engine) -> u32 {
        e.put_vtable(
            0x4400_0000,
            &[0, 0, 0, 0x4500_000c, 0x4500_0010, 0x4500_0014],
        );
        let collector = e.mem.alloc(0x14);
        e.mem.set_u32(collector, 0x4400_0000);
        e.register(GET_ALLOCATED_SIZE, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });
        e.register(0x4500_000c, |_, _| Ret::default());
        e.register(0x4500_0014, |_, _| Ret::default());
        collector
    }

    fn shape(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x40);
        let sections = e.mem.alloc(0x40);
        for (i, (first, second)) in [(0x1000u32, 0x1001u32), (0, 0x1003)]
            .into_iter()
            .enumerate()
        {
            let section = sections + 0x20 * i as u32;
            e.mem.set_u32(section, first);
            e.mem.set_u32(section + 4, second);
            e.mem.set_u8(section + 8, 3);
            e.mem.set_u32(section + 0xc, 5 + i as u32);
            e.mem.set_u8(section + 0x10, 1);
            e.mem.set_u32(section + 0x14, 0x2000 + i as u32);
            e.mem.set_u32(section + 0x18, 0x3000 + i as u32);
            e.mem.set_u32(section + 0x1c, 0x4000 + i as u32);
        }
        e.mem.set_u32(this + 8, sections);
        e.mem.set_u32(this + 0xc, 2);
        e.mem.set_u32(this + 0x10, 4);
        let indices16 = e.mem.alloc(16);
        e.mem.set_u32(this + 0x14, indices16);
        e.mem.set_u32(this + 0x18, 6);
        e.mem.set_u32(this + 0x1c, 8);
        let indices32 = e.mem.alloc(32);
        e.mem.set_u32(this + 0x20, indices32);
        e.mem.set_u32(this + 0x24, 3);
        e.mem.set_u32(this + 0x28, 0x10);
        this
    }

    #[test]
    fn hk_memory_mesh_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00e4_a0c0,
            hkmemorymeshshape_object::hk_memory_mesh_shape_calc_content_statistics(Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = shape(e);
            let collector = install_collector(e);

            args![this, collector, case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d0_6f80])
        .run()
        .assert_same();
    }
}
mod hkmemorystreamreader_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmemorystreamreader_object;
    use engine_typed::havok::HAVOK;
    fn reader(e: &mut Engine, bytes: &[u8]) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0, 0, 0x00e0_59a0]);
        let buffer = e.mem.alloc(bytes.len() as u32);
        e.mem.write(buffer, bytes);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, 0x4400_0000);
        e.mem.set_u32(this + 8, buffer);
        e.mem.set_u32(this + 0x10, bytes.len() as u32);
        e.mem.set_u32(this + 0x14, 0xffff_ffff);
        this
    }

    #[test]
    fn hk_memory_stream_reader_skip() {
        Diff::new(entry!(0x00e0_5af0, hkmemorystreamreader_object::hk_memory_stream_reader_skip(Ptr, i32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let this = reader(e, &[0; 10]);

                args![this, 4i32-case.word(0) as i32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkmatrix3_sdk {
    use super::hkmatrix3_dispatch::store_lanes;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmatrix3_sdk;
    use engine_typed::havok::HAVOK;

    const SAMPLE: [[f32; 3]; 3] = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];

    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }

    const IDENTITY: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    #[test]
    fn columns_scaled_by_lane_zero_of_a_vector() {
        Diff::new(entry!(
            0x00cd_4c70,
            hkmatrix3_sdk::columns_scaled_by_lane_zero_of_a_vector(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let m = matrix(e, SAMPLE);
            let scale = e.mem.alloc(16);
            e.mem.set_f32(scale, 2.0 + case.word(0) as f32);
            e.mem.set_f32(scale + 4, 100.0);
            args![m, scale].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_matrix3_set_mul() {
        Diff::new(entry!(
            0x00cd_4d40,
            hkmatrix3_sdk::hk_matrix3_set_mul(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let b = matrix(e, SAMPLE);
            let scale = e.mem.alloc(16);
            e.mem.set_f32(scale, 3.0 + case.word(0) as f32);
            let this = e.mem.alloc(0x30);
            args![this, scale, b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_mul_adds_the_scaled_columns() {
        Diff::new(entry!(
            0x00cd_4d90,
            hkmatrix3_sdk::add_mul_adds_the_scaled_columns(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let b = matrix(e, SAMPLE);
            let scale = e.mem.alloc(16);
            e.mem.set_f32(scale, 3.0 + case.word(0) as f32);
            let this = matrix(e, IDENTITY);
            args![this, scale, b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_matrix3_add() {
        Diff::new(entry!(0x00cd_5140, hkmatrix3_sdk::hk_matrix3_add(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let a = matrix(e, SAMPLE);
                let b = matrix(e, IDENTITY);
                e.mem.set_f32(b, 1.0 + case.word(0) as f32);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkmemorymeshshape_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmemorymeshshape_sdk;
    const CALCULATE_NUM_INDICES: u32 = 0x00e6_0cb0;

    fn shape(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x40);
        let sections = e.mem.alloc(0x40);
        for (i, (first, second)) in [(0x1000u32, 0x1001u32), (0, 0x1003)]
            .into_iter()
            .enumerate()
        {
            let section = sections + 0x20 * i as u32;
            e.mem.set_u32(section, first);
            e.mem.set_u32(section + 4, second);
            e.mem.set_u8(section + 8, 3);
            e.mem.set_u32(section + 0xc, 5 + i as u32);
            e.mem.set_u8(section + 0x10, 1);
            e.mem.set_u32(section + 0x14, 0x2000 + i as u32);
            e.mem.set_u32(section + 0x18, 0x3000 + i as u32);
            e.mem.set_u32(section + 0x1c, 0x4000 + i as u32);
        }
        e.mem.set_u32(this + 8, sections);
        e.mem.set_u32(this + 0xc, 2);
        e.mem.set_u32(this + 0x10, 4);
        let indices16 = e.mem.alloc(16);
        e.mem.set_u32(this + 0x14, indices16);
        e.mem.set_u32(this + 0x18, 6);
        e.mem.set_u32(this + 0x1c, 8);
        let indices32 = e.mem.alloc(32);
        e.mem.set_u32(this + 0x20, indices32);
        e.mem.set_u32(this + 0x24, 3);
        e.mem.set_u32(this + 0x28, 0x10);
        this
    }

    #[test]
    fn hk_memory_mesh_shape_lock_section() {
        Diff::new(entry!(
            0x00e4_a040,
            hkmemorymeshshape_sdk::hk_memory_mesh_shape_lock_section(Ptr, u32, u32, Ptr)
        ))
        .goes_by_address(&[0x00e6_0cb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = shape(e);
            e.register(CALCULATE_NUM_INDICES, |_, a| Ret {
                eax: a[0] * 100 + a[1],
                ..Ret::default()
            });
            let out = e.mem.alloc(0x28);
            e.mem.write(out, &[0xcd; 0x28]);
            let _sections = e.mem.u32(this + 8);
            args![this, 0u32, 3u32 - case.word(0), out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmemoryrouter_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmemoryrouter_sdk;
    use engine_typed::havok::HAVOK;
    fn heap_router(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0x4500_0000, 0x4500_0001]);
        let router = e.mem.alloc(8);
        e.mem.set_u32(router, 0x4400_0000);
        e.register(0x4500_0000, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(0x4500_0001, |_, _| Ret::default());
        router
    }

    #[test]
    fn hk_memory_router_aligned_alloc() {
        Diff::new(entry!(0x00c8_5620, hkmemoryrouter_sdk::hk_memory_router_aligned_alloc(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let router = heap_router(e);
args![router, 0x30u32+0x10*case.word(0), 0x40u32].to_vec()
}).run().assert_same();
    }
}
mod hkmemorystreamreader_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmemorystreamreader_sdk;
    const MEM_COPY: u32 = 0x00cb_1260;

    fn reader(e: &mut Engine, bytes: &[u8]) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0, 0, 0x00e0_59a0]);
        let buffer = e.mem.alloc(bytes.len() as u32);
        e.mem.write(buffer, bytes);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, 0x4400_0000);
        e.mem.set_u32(this + 8, buffer);
        e.mem.set_u32(this + 0x10, bytes.len() as u32);
        e.mem.set_u32(this + 0x14, 0xffff_ffff);
        this
    }

    fn copy_double(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    }

    #[test]
    fn hk_memory_stream_reader_read() {
        Diff::new(entry!(0x00e0_5a80, hkmemorystreamreader_sdk::hk_memory_stream_reader_read(Ptr, Ptr, i32) -> i32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.register(MEM_COPY, copy_double);
        let this = reader(e, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        let out = e.mem.alloc(16);
args![this, out, 4i32-case.word(0) as i32].to_vec()
}).goes_by_address(&[0x00cb_1260])
.run().assert_same();
    }
}
mod hkmatrix3_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmatrix3_service;
    use engine_typed::havok::HAVOK;
    const ABS_MASK: u32 = 0x0101_7d10;

    const DETERMINANT_FLOOR_F32: u32 = 0x010c_b414;

    const DETERMINANT_FLOOR_F64: u32 = 0x010c_b418;

    const NEGATIVE_ZERO_F32: u32 = 0x010c_4990;

    const ONE_F32: u32 = 0x0101_2068;

    const ONE_F64: u32 = 0x0101_2070;

    use super::hkmatrix3_dispatch::store_lanes;

    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }

    fn setup_constants(e: &mut Engine) {
        setup_mask(e);
        e.mem.set_u32(NEGATIVE_ZERO_F32, 0x8000_0000);
        e.mem.set_f32(ONE_F32, 1.0);
        e.mem.set_f64(ONE_F64, 1.0);
        e.mem.set_u32(DETERMINANT_FLOOR_F32, 0x1d00_0000);
        e.mem.set_u64(DETERMINANT_FLOOR_F64, 0x3ba0_0000_0000_0000);
    }

    fn setup_mask(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
    }

    #[test]
    fn hk_matrix3_invert() {
        Diff::new(entry!(0x00cd_4f10, hkmatrix3_service::hk_matrix3_invert(Ptr, f32) -> u32))
            .family(&HAVOK)
            // The translation transposes in place without a separate engine call.
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                setup_constants(e);
                let columns = [[1.0, 2.0, 3.0], [0.0, 1.0, 4.0], [5.0, 6.0, 0.0]];
                let m = matrix(e, columns);
                args![m, 0.001f32 + 0.001 * case.word(0) as f32].to_vec()
            })
            .translation_calls_plainly(&[0x00cd_4b60])
            .run()
            .assert_same();
    }
}
mod hkmatrix3_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmatrix3_state;
    use engine_typed::havok::HAVOK;
    fn load_lanes(e: &Engine, addr: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    use super::hkmatrix3_dispatch::store_lanes;

    type Lanes = [f32; 4];

    const IDENTITY: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    const SAMPLE: [[f32; 3]; 3] = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];

    fn elements(e: &Engine, m: u32) -> [[f32; 3]; 3] {
        std::array::from_fn(|c| {
            let lanes = load_lanes(e, m + 16 * c as u32);
            [lanes[0], lanes[1], lanes[2]]
        })
    }

    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }

    #[test]
    fn hk_matrix3_sub() {
        Diff::new(entry!(
            0x00cd_5180,
            hkmatrix3_state::hk_matrix3_sub(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let a = matrix(e, SAMPLE);
            let b = matrix(e, IDENTITY);
            e.call(0x00cd_5140, &args![a, b]);
            assert_eq!(
                elements(e, a),
                [[2.0, 2.0, 3.0], [4.0, 6.0, 6.0], [7.0, 8.0, 10.0]]
            );
            assert_eq!(e.mem.f32(a + 0xc), 18.0);
            e.mem.set_f32(b, 1.0 + case.word(0) as f32);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmathtypes_streaming {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmathtypes_streaming;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_math_hk_floor() {
        Diff::new(entry!(0x00cb_fd80, hkmathtypes_streaming::hk_math_hk_floor(f32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|_, case| args![-2.125f32 + case.word(0) as f32].to_vec())
            .run()
            .assert_same();
    }
}
mod hkmatrix3_vector {
    use super::hkmatrix3_dispatch::store_lanes;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::matrix_and_memory_ops::hkmatrix3_vector;
    use engine_typed::havok::HAVOK;

    const IDENTITY: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    const SAMPLE: [[f32; 3]; 3] = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];

    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }

    #[test]
    fn matrix_transpose_times_matrix() {
        Diff::new(entry!(
            0x00cd_4bf0,
            hkmatrix3_vector::matrix_transpose_times_matrix(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let a = matrix(e, SAMPLE);
            let b = matrix(e, IDENTITY);
            let this = e.mem.alloc(0x30);
            e.mem.set_f32(b, 1.0 + case.word(0) as f32);
            args![this, a, b].to_vec()
        })
        .run()
        .assert_same();
    }
}
