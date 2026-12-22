//! Differential fixtures for Havok box contacts, motion and constraints.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
trait FloatDiff {
    fn rounded(self) -> Self;
    fn havok_float(self) -> Self;
}
impl FloatDiff for engine_core::typed::diff::Diff {
    fn rounded(self) -> Self {
        self.control_words(ROUNDING_BY_THREAD)
            .allow_nan_payloads()
            .max_calls(2000)
    }
    fn havok_float(self) -> Self {
        self.family(&engine_typed::havok::HAVOK).rounded()
    }
}
mod hkpboxboxcollisiondetection_box_axes {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxboxcollisiondetection_box_axes;
    use std::cell::RefCell;
    use std::rc::Rc;
    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const ABS_MASK: u32 = 0x0101_7d10;

    const ALIGNED_LIMIT: u32 = 0x010d_5378;

    const DIRECTION_LIMIT: u32 = 0x0107_d1b8;

    const DIRECTION_SCALE: u32 = 0x010c_e488;

    const EPSILON: u32 = 0x010c_9300;

    const FOUR: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_1588;

    const LENGTH_FILL: u32 = 0x010d_5360;

    const LENGTH_LIMIT: u32 = 0x010d_5364;

    const MINIMUM_SCALE: u32 = 0x0103_c7c8;

    const MINUS_TWO: u32 = 0x0106_d4c8;

    const NEARLY_ONE: u32 = 0x010d_5370;

    const NEIGHBOUR_MASKS: u32 = 0x010d_5350;

    const SIGN_ROWS: u32 = 0x010d_52d0;

    const SMALL_NEGATIVE: u32 = 0x010d_5368;

    const SMALL_POSITIVE: u32 = 0x0107_18c0;

    const THRESHOLD_SCALE: u32 = 0x0109_8bf8;

    const USED_UP: u32 = 0x0104_e148;

    const X87_SQRT: u32 = 0x00ec_6040;

    const FILLER_BITS: u32 = 0xdbb1_a2bc;

    const USED_UP_BITS: u32 = 0xff7f_ffee;

    fn overlap(e: &mut Engine) -> (u32, u32) {
        let t = state(e);
        store_vec(e, t + 0x60, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, t + 0x70, [0.25, 0.5, 0.75, 0.0]);
        store_vec(e, t + 0xc0, [0.5, -1.0, 1.5, 0.0]);
        store_vec(e, t + 0xd0, [0.1, 0.2, 0.3, 0.0]);
        let tolerance = e.mem.alloc(0x10);
        (t, tolerance)
    }

    pub(super) fn state(e: &mut Engine) -> u32 {
        let t = e.mem.alloc(0x180);
        for axis in 0..3u32 {
            let mut row = [0.0f32; 4];
            row[axis as usize] = 1.0;
            store_vec(e, t + 0x20 + 0x10 * axis, row);
        }
        t
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    fn edge_info(e: &mut Engine) -> u32 {
        let info = e.mem.alloc(0x40);
        e.mem.set_u32(info + 0x38, 0x00);
        e.mem.set_u32(info + 0x3c, 0x71);
        info
    }

    pub(super) fn scene(e: &mut Engine) -> u32 {
        let t = state(e);
        store_vec(e, t + 0x50, [0.2, 0.3, 3.0, 0.0]);
        store_vec(e, t + 0x60, [1.0, 1.0, 1.0, 0.0]);
        store_vec(e, t + 0x70, [1.0, 1.0, 1.0, 0.0]);
        store_vec(e, t + 0x90, [10.0; 4]);
        store_vec(e, t + 0xa0, [10.0; 4]);
        e.mem.set_f32(t + 0xb0, 2.0);
        e.mem.set_f32(t + 0xb4, 0.01);
        store_vec(e, t + 0xc0, [0.5, -1.0, 1.5, 0.0]);
        store_vec(e, t + 0xd0, [0.1, 0.2, 0.3, 0.0]);
        t
    }

    fn helper_scene(e: &mut Engine, created: u32) -> Helper {
        let t = scene(e);
        let (m14, m18) = (
            transform(e, [10.0, 20.0, 30.0, 0.0]),
            transform(e, [1.0, 2.0, 3.0, 0.0]),
        );
        e.mem.set_u32(t + 0x14, m14);
        e.mem.set_u32(t + 0x18, m18);
        e.mem.set_u32(t, 0x1111);
        e.mem.set_u32(t + 4, 0x2222);
        e.mem.set_u32(t + 8, 0x3333);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, CREATE_POINT);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(t + 0xc, object);
        let records = e.mem.alloc(0x200);
        let record = records + 0x80;
        let cell = e.mem.alloc(0x100);
        e.mem.set_u32(cell, record);
        e.mem.set_u32(t + 0x10, cell);
        let calls = Words::default();
        let sink = Rc::clone(&calls);
        e.register_double(CREATE_POINT, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax: created,
                ..Ret::default()
            }
        });
        let manifold = new_manifold(e, &[]);
        Helper { t, manifold }
    }

    const CREATE_POINT: u32 = 0x00ee_0000;

    struct Helper {
        t: u32,
        manifold: u32,
    }

    type Words = Rc<RefCell<Vec<Vec<u32>>>>;

    pub(super) fn new_manifold(e: &mut Engine, entries: &[[u8; 2]]) -> u32 {
        let manifold = e.mem.alloc(0x30);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u8(manifold + 4 * index as u32, entry[0]);
            e.mem.set_u8(manifold + 4 * index as u32 + 1, entry[1]);
        }
        e.mem.set_u8(manifold + 0x21, entries.len() as u8);
        e.mem.set_u8(manifold + 0x22, 0xaa);
        manifold
    }

    pub(super) fn transform(e: &mut Engine, translation: Vec4) -> u32 {
        let matrix = e.mem.alloc(0x40);
        for axis in 0..3u32 {
            let mut row = [0.0f32; 4];
            row[axis as usize] = 1.0;
            store_vec(e, matrix + 0x10 * axis, row);
        }
        store_vec(e, matrix + 0x30, translation);
        matrix
    }

    const FEATURES: [(u32, u32); 14] = [
        (0xe0, 0),
        (0xe4, 1),
        (0xe8, 2),
        (0xf0, 4),
        (0xf4, 5),
        (0xf8, 6),
        (0x100, 8),
        (0x104, 9),
        (0x108, 10),
        (0x110, 12),
        (0x114, 13),
        (0x118, 14),
        (0x120, 16),
        (0x124, 17),
    ];

    fn closest_scene(e: &mut Engine) -> (u32, u32, u32, u32) {
        let t = scene(e);
        let codes = e.mem.alloc(4);
        let out = e.mem.alloc(0x40);
        let manifold = new_manifold(e, &[]);
        (t, codes, out, manifold)
    }

    fn separations(e: &mut Engine, t: u32, values: &[(u32, f32)]) {
        for (offset, _) in FEATURES {
            e.mem.set_f32(t + offset, -5.0);
        }
        e.mem.set_f32(t + 0x128, -9.0);
        for (offset, value) in values {
            e.mem.set_f32(t + offset, *value);
        }
    }

    const PREPARE_QUERY: u32 = 0x00d4_0940;

    fn calculate_scene(e: &mut Engine) -> (u32, u32, u32) {
        let t = scene(e);
        store_vec(e, t + 0x50, [0.5, -1.0, 1.5, 0.0]);
        store_vec(e, t + 0xd0, [0.5, -1.0, 1.5, 0.0]);
        let (m14, m18) = (
            transform(e, [10.0, 20.0, 30.0, 0.0]),
            transform(e, [1.0, 2.0, 3.0, 0.0]),
        );
        e.mem.set_u32(t + 0x14, m14);
        e.mem.set_u32(t + 0x18, m18);
        e.register_double(PREPARE_QUERY, |_, _| Ret::default());
        let result = e.mem.alloc(4);
        let out = e.mem.alloc(0x20);
        (t, result, out)
    }

    #[test]
    fn check_intersection() {
        Diff::new(entry!(0x00db_0ec0, hkpboxboxcollisiondetection_box_axes::check_intersection(Ptr, Ptr) -> u32)).havok_float()
            .inputs(&[Input::Of(&[1,3,10,11])]).goes_by_address(&[0x00ec_6040])
            .setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(EPSILON, f64::from(f32::EPSILON));
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.set_global(LENGTH_LIMIT, f32::from_bits(0x4479_ffff));
                e.mem.set_u32(LENGTH_FILL, FILLER_BITS);
                e.set_global(MINUS_TWO, -2.0f64);
                e.set_global(FOUR, 4.0f64);
                e.set_global(NEARLY_ONE, f64::from_bits(0x3fef_ffff_c000_0000));
                e.set_global(HALF, 0.5f64);
                e.set_global(DIRECTION_SCALE, f64::from_bits(0x3f81_9999_a000_0000));
                e.set_global(DIRECTION_LIMIT, f64::from_bits(0x3fee_6666_6000_0000));
                e.set_global(MINIMUM_SCALE, f64::from_bits(0x3fa9_9999_a000_0000));
                e.set_global(ALIGNED_LIMIT, f64::from_bits(0x3fef_5c29_0000_0000));
                let masks: [u16; 7] = [0x50, 0x30, 0x60, 0x10, 0x20, 0x40, 0x00];
                for (index, word) in masks.into_iter().enumerate() {
                    e.mem.set_u16(NEIGHBOUR_MASKS + 2 * index as u32, word);
                }
                e.set_global(THRESHOLD_SCALE, f64::from_bits(0x3fef_f7ce_e000_0000));
                e.mem.set_u32(SMALL_POSITIVE, 0x3727_c5ac);
                e.mem.set_u32(SMALL_NEGATIVE, 0xb727_c5ac);
                e.mem.set_u32(USED_UP, USED_UP_BITS);
                for lane in 0..4 {
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }
                for row in 0..8u32 {
                    let sign = |bit: u32| if row & bit != 0 { -1.0 } else { 1.0 };
                    store_vec(e, SIGN_ROWS + 0x10 * row, [sign(1), sign(2), sign(4), 0.0]);
                }
                e.register_double(X87_SQRT, |_, a| {
                    let mut next = 0;
                    Ret {
                        st0: f64::take(a, &mut next).sqrt(),
                        ..Ret::default()
                    }
                });
                let (t, tolerance) = overlap(e);
                if case.word(0) == 11 {
                    store_vec(e, t + 0x20, [0.921_061, -0.297_843_58, 0.250_870_2, 0.0]);
                    store_vec(e, t + 0x30, [0.389_418_33, 0.704_466_3, -0.593_363_76, 0.0]);
                    store_vec(e, t + 0x40, [0.0, 0.644_217_67, 0.764_842_2, 0.0]);
                    store_vec(e, t + 0x60, [1.3, 1.7, 1.1, 0.0]);
                    store_vec(e, t + 0x70, [0.7, 0.9, 0.6, 0.0]);
                    store_vec(e, t + 0xc0, [0.3, -0.2, 0.15, 0.0]);
                    store_vec(e, t + 0xd0, [0.373_517_54, -0.113_072_32, -0.014_117_2, 0.0]);
                    store_vec(e, tolerance, [0.2; 4]);
                } else {
                    e.mem.set_f32(t + 0xc0, case.word(0) as f32 * 0.5);
                }
                args![t, tolerance].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn is_valid_edge_edge() {
        Diff::new(entry!(0x00db_15a0, hkpboxboxcollisiondetection_box_axes::is_valid_edge_edge(Ptr, Ptr, Ptr) -> Ptr)).havok_float()
            .inputs(&[Input::Of(&[0x71,0x72,0x32])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(EPSILON, f64::from(f32::EPSILON));
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.set_global(LENGTH_LIMIT, f32::from_bits(0x4479_ffff));
                e.mem.set_u32(LENGTH_FILL, FILLER_BITS);
                e.set_global(MINUS_TWO, -2.0f64);
                e.set_global(FOUR, 4.0f64);
                e.set_global(NEARLY_ONE, f64::from_bits(0x3fef_ffff_c000_0000));
                e.set_global(HALF, 0.5f64);
                e.set_global(DIRECTION_SCALE, f64::from_bits(0x3f81_9999_a000_0000));
                e.set_global(DIRECTION_LIMIT, f64::from_bits(0x3fee_6666_6000_0000));
                e.set_global(MINIMUM_SCALE, f64::from_bits(0x3fa9_9999_a000_0000));
                e.set_global(ALIGNED_LIMIT, f64::from_bits(0x3fef_5c29_0000_0000));
                let masks: [u16; 7] = [0x50, 0x30, 0x60, 0x10, 0x20, 0x40, 0x00];
                for (index, word) in masks.into_iter().enumerate() {
                    e.mem.set_u16(NEIGHBOUR_MASKS + 2 * index as u32, word);
                }
                e.set_global(THRESHOLD_SCALE, f64::from_bits(0x3fef_f7ce_e000_0000));
                e.mem.set_u32(SMALL_POSITIVE, 0x3727_c5ac);
                e.mem.set_u32(SMALL_NEGATIVE, 0xb727_c5ac);
                e.mem.set_u32(USED_UP, USED_UP_BITS);
                for lane in 0..4 {
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }
                for row in 0..8u32 {
                    let sign = |bit: u32| if row & bit != 0 { -1.0 } else { 1.0 };
                    store_vec(e, SIGN_ROWS + 0x10 * row, [sign(1), sign(2), sign(4), 0.0]);
                }
                e.register_double(X87_SQRT, |_, a| {
                    let mut next = 0;
                    Ret {
                        st0: f64::take(a, &mut next).sqrt(),
                        ..Ret::default()
                    }
                });
                let t = scene(e);
                let info = edge_info(e);
                if case.word(0) == 0x32 {
                    store_vec(e, t + 0x60, [1.3, 1.7, 1.1, 0.0]);
                    store_vec(e, t + 0x70, [0.7, 0.9, 0.6, 0.0]);
                    store_vec(e, t + 0x50, [0.3, -0.2, 2.1, 0.0]);
                    e.mem.set_f32(t + 0xb0, 2.5);
                }
                e.mem.set_u32(info + 0x3c, case.word(0));
                let valid = e.mem.alloc(4);
                e.mem.set_u8(valid, 0xaa);
                args![t, valid, info].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn add_additional_edge_helper() {
        Diff::new(entry!(
            0x00db_1990,
            hkpboxboxcollisiondetection_box_axes::add_additional_edge_helper(Ptr, Ptr, Ptr, f32)
        ))
        .havok_float()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(LENGTH_LIMIT, f32::from_bits(0x4479_ffff));
            e.mem.set_u32(LENGTH_FILL, FILLER_BITS);
            e.set_global(MINUS_TWO, -2.0f64);
            e.set_global(FOUR, 4.0f64);
            e.set_global(NEARLY_ONE, f64::from_bits(0x3fef_ffff_c000_0000));
            e.set_global(HALF, 0.5f64);
            e.set_global(DIRECTION_SCALE, f64::from_bits(0x3f81_9999_a000_0000));
            e.set_global(DIRECTION_LIMIT, f64::from_bits(0x3fee_6666_6000_0000));
            e.set_global(MINIMUM_SCALE, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(ALIGNED_LIMIT, f64::from_bits(0x3fef_5c29_0000_0000));
            let masks: [u16; 7] = [0x50, 0x30, 0x60, 0x10, 0x20, 0x40, 0x00];
            for (index, word) in masks.into_iter().enumerate() {
                e.mem.set_u16(NEIGHBOUR_MASKS + 2 * index as u32, word);
            }
            e.set_global(THRESHOLD_SCALE, f64::from_bits(0x3fef_f7ce_e000_0000));
            e.mem.set_u32(SMALL_POSITIVE, 0x3727_c5ac);
            e.mem.set_u32(SMALL_NEGATIVE, 0xb727_c5ac);
            e.mem.set_u32(USED_UP, USED_UP_BITS);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            for row in 0..8u32 {
                let sign = |bit: u32| if row & bit != 0 { -1.0 } else { 1.0 };
                store_vec(e, SIGN_ROWS + 0x10 * row, [sign(1), sign(2), sign(4), 0.0]);
            }
            e.register_double(X87_SQRT, |_, a| {
                let mut next = 0;
                Ret {
                    st0: f64::take(a, &mut next).sqrt(),
                    ..Ret::default()
                }
            });
            let h = helper_scene(e, 0x123);
            let address = e.mem.alloc(4);
            e.mem.set_u8(address, 0x80);
            e.mem.set_u8(address + 1, 0x71);
            let threshold = if case.word(0) == 3 {
                store_vec(e, h.t + 0x60, [1.3, 1.7, 1.1, 0.0]);
                store_vec(e, h.t + 0x70, [0.7, 0.9, 0.6, 0.0]);
                0.3f32
            } else {
                case.word(0) as f32 * 0.5
            };
            args![h.t, h.manifold, address, threshold].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn find_closest_point() {
        Diff::new(entry!(0x00db_1ed0, hkpboxboxcollisiondetection_box_axes::find_closest_point(Ptr, Ptr, Ptr, Ptr) -> u32)).havok_float()
            .inputs(&[Input::Of(&[1,2,4,5])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(EPSILON, f64::from(f32::EPSILON));
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.set_global(LENGTH_LIMIT, f32::from_bits(0x4479_ffff));
                e.mem.set_u32(LENGTH_FILL, FILLER_BITS);
                e.set_global(MINUS_TWO, -2.0f64);
                e.set_global(FOUR, 4.0f64);
                e.set_global(NEARLY_ONE, f64::from_bits(0x3fef_ffff_c000_0000));
                e.set_global(HALF, 0.5f64);
                e.set_global(DIRECTION_SCALE, f64::from_bits(0x3f81_9999_a000_0000));
                e.set_global(DIRECTION_LIMIT, f64::from_bits(0x3fee_6666_6000_0000));
                e.set_global(MINIMUM_SCALE, f64::from_bits(0x3fa9_9999_a000_0000));
                e.set_global(ALIGNED_LIMIT, f64::from_bits(0x3fef_5c29_0000_0000));
                let masks: [u16; 7] = [0x50, 0x30, 0x60, 0x10, 0x20, 0x40, 0x00];
                for (index, word) in masks.into_iter().enumerate() {
                    e.mem.set_u16(NEIGHBOUR_MASKS + 2 * index as u32, word);
                }
                e.set_global(THRESHOLD_SCALE, f64::from_bits(0x3fef_f7ce_e000_0000));
                e.mem.set_u32(SMALL_POSITIVE, 0x3727_c5ac);
                e.mem.set_u32(SMALL_NEGATIVE, 0xb727_c5ac);
                e.mem.set_u32(USED_UP, USED_UP_BITS);
                for lane in 0..4 {
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }
                for row in 0..8u32 {
                    let sign = |bit: u32| if row & bit != 0 { -1.0 } else { 1.0 };
                    store_vec(e, SIGN_ROWS + 0x10 * row, [sign(1), sign(2), sign(4), 0.0]);
                }
                e.register_double(X87_SQRT, |_, a| {
                    let mut next = 0;
                    Ret {
                        st0: f64::take(a, &mut next).sqrt(),
                        ..Ret::default()
                    }
                });
                let (t, codes, out, manifold) = closest_scene(e);
                if case.word(0) == 5 {
                    store_vec(e, t + 0x60, [1.3, 1.7, 1.1, 0.0]);
                    store_vec(e, t + 0x70, [0.7, 0.9, 0.6, 0.0]);
                    separations(e, t, &[(0xe0, -3.3), (0xe4, -0.3), (0xe8, -2.7)]);
                } else {
                    separations(
                        e,
                        t,
                        &[(0xe0, -3.0), (0xe4, -(case.word(0) as f32)), (0xe8, -2.0)],
                    );
                }
                args![t, manifold, codes, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn calculate_closest_point() {
        Diff::new(entry!(0x00db_2750, hkpboxboxcollisiondetection_box_axes::calculate_closest_point(Ptr, Ptr, Ptr) -> Ptr)).rounded()
            .inputs(&[Input::Of(&[0,1,3,8])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(EPSILON, f64::from(f32::EPSILON));
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                e.set_global(LENGTH_LIMIT, f32::from_bits(0x4479_ffff));
                e.mem.set_u32(LENGTH_FILL, FILLER_BITS);
                e.set_global(MINUS_TWO, -2.0f64);
                e.set_global(FOUR, 4.0f64);
                e.set_global(NEARLY_ONE, f64::from_bits(0x3fef_ffff_c000_0000));
                e.set_global(HALF, 0.5f64);
                e.set_global(DIRECTION_SCALE, f64::from_bits(0x3f81_9999_a000_0000));
                e.set_global(DIRECTION_LIMIT, f64::from_bits(0x3fee_6666_6000_0000));
                e.set_global(MINIMUM_SCALE, f64::from_bits(0x3fa9_9999_a000_0000));
                e.set_global(ALIGNED_LIMIT, f64::from_bits(0x3fef_5c29_0000_0000));
                let masks: [u16; 7] = [0x50, 0x30, 0x60, 0x10, 0x20, 0x40, 0x00];
                for (index, word) in masks.into_iter().enumerate() {
                    e.mem.set_u16(NEIGHBOUR_MASKS + 2 * index as u32, word);
                }
                e.set_global(THRESHOLD_SCALE, f64::from_bits(0x3fef_f7ce_e000_0000));
                e.mem.set_u32(SMALL_POSITIVE, 0x3727_c5ac);
                e.mem.set_u32(SMALL_NEGATIVE, 0xb727_c5ac);
                e.mem.set_u32(USED_UP, USED_UP_BITS);
                for lane in 0..4 {
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }
                for row in 0..8u32 {
                    let sign = |bit: u32| if row & bit != 0 { -1.0 } else { 1.0 };
                    store_vec(e, SIGN_ROWS + 0x10 * row, [sign(1), sign(2), sign(4), 0.0]);
                }
                e.register_double(X87_SQRT, |_, a| {
                    let mut next = 0;
                    Ret {
                        st0: f64::take(a, &mut next).sqrt(),
                        ..Ret::default()
                    }
                });
                let (t, result, out) = calculate_scene(e);
                if case.word(0) == 3 {
                    store_vec(e, t + 0x60, [1.3, 1.7, 1.1, 0.0]);
                    store_vec(e, t + 0x70, [0.7, 0.9, 0.6, 0.0]);
                    e.mem.set_f32(t + 0x50, 0.3);
                } else {
                    e.mem.set_f32(t + 0x50, case.word(0) as f32 * 0.5);
                }
                args![t, result, out].to_vec()
            })
            .goes_by_address(&[0x00db_0920,0x00d4_0940,0x00db_0ec0,0x00db_1ed0]).run()
            .assert_same();
    }
}
mod hkpboxboxcollisiondetection_box_query {
    use super::hkpboxboxcollisiondetection_box_axes::new_manifold;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxboxcollisiondetection_box_query;
    use engine_typed::havok::HAVOK;

    #[test]
    fn check_completeness() {
        Diff::new(entry!(
            0x00db_0b00,
            hkpboxboxcollisiondetection_box_query::check_completeness(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[3, 4])])
        .setup(|e, case| {
            let m = new_manifold(e, &[[0, 0], [1, 1], [2, 2]]);
            e.mem.set_u8(m + 0x20, case.word(0) as u8);
            args![m, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpboxboxcollisiondetection_box_refresh {
    use super::hkpboxboxcollisiondetection_box_axes::scene;
    use super::hkpboxboxcollisiondetection_box_axes::transform;
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxboxcollisiondetection_box_refresh;
    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const ABS_MASK: u32 = 0x0101_7d10;

    const ALIGNED_LIMIT: u32 = 0x010d_5378;

    const DIRECTION_LIMIT: u32 = 0x0107_d1b8;

    const DIRECTION_SCALE: u32 = 0x010c_e488;

    const EPSILON: u32 = 0x010c_9300;

    const FOUR: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_1588;

    const LENGTH_FILL: u32 = 0x010d_5360;

    const LENGTH_LIMIT: u32 = 0x010d_5364;

    const MINIMUM_SCALE: u32 = 0x0103_c7c8;

    const MINUS_TWO: u32 = 0x0106_d4c8;

    const NEARLY_ONE: u32 = 0x010d_5370;

    const NEIGHBOUR_MASKS: u32 = 0x010d_5350;

    const PREPARE_QUERY: u32 = 0x00d4_0940;

    const SIGN_ROWS: u32 = 0x010d_52d0;

    const SMALL_NEGATIVE: u32 = 0x010d_5368;

    const SMALL_POSITIVE: u32 = 0x0107_18c0;

    const THRESHOLD_SCALE: u32 = 0x0109_8bf8;

    const USED_UP: u32 = 0x0104_e148;

    const X87_SQRT: u32 = 0x00ec_6040;

    const CREATE_POINT: u32 = 0x00ee_0000;

    const DROP_POINT: u32 = 0x00ee_0010;

    const FILLER_BITS: u32 = 0xdbb1_a2bc;

    const USED_UP_BITS: u32 = 0xff7f_ffee;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    #[test]
    fn calc_manifold() {
        Diff::new(entry!(
            0x00db_2960,
            hkpboxboxcollisiondetection_box_refresh::calc_manifold(Ptr, Ptr)
        ))
        .rounded()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(LENGTH_LIMIT, f32::from_bits(0x4479_ffff));
            e.mem.set_u32(LENGTH_FILL, FILLER_BITS);
            e.set_global(MINUS_TWO, -2.0f64);
            e.set_global(FOUR, 4.0f64);
            e.set_global(NEARLY_ONE, f64::from_bits(0x3fef_ffff_c000_0000));
            e.set_global(HALF, 0.5f64);
            e.set_global(DIRECTION_SCALE, f64::from_bits(0x3f81_9999_a000_0000));
            e.set_global(DIRECTION_LIMIT, f64::from_bits(0x3fee_6666_6000_0000));
            e.set_global(MINIMUM_SCALE, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(ALIGNED_LIMIT, f64::from_bits(0x3fef_5c29_0000_0000));
            let masks: [u16; 7] = [0x50, 0x30, 0x60, 0x10, 0x20, 0x40, 0x00];
            for (index, word) in masks.into_iter().enumerate() {
                e.mem.set_u16(NEIGHBOUR_MASKS + 2 * index as u32, word);
            }
            e.set_global(THRESHOLD_SCALE, f64::from_bits(0x3fef_f7ce_e000_0000));
            e.mem.set_u32(SMALL_POSITIVE, 0x3727_c5ac);
            e.mem.set_u32(SMALL_NEGATIVE, 0xb727_c5ac);
            e.mem.set_u32(USED_UP, USED_UP_BITS);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            for row in 0..8u32 {
                let sign = |bit: u32| if row & bit != 0 { -1.0 } else { 1.0 };
                store_vec(e, SIGN_ROWS + 0x10 * row, [sign(1), sign(2), sign(4), 0.0]);
            }
            e.register_double(X87_SQRT, |_, a| {
                let mut next = 0;
                Ret {
                    st0: f64::take(a, &mut next).sqrt(),
                    ..Ret::default()
                }
            });
            let entries: &[[u8; 2]] = if case.word(0) == 0 {
                &[[0, 0], [0, 0x20]]
            } else {
                &[[0, 0], [4, 8], [0x80, 0x71]]
            };
            let t = scene(e);
            let (m14, m18) = (
                transform(e, [10.0, 20.0, 30.0, 0.0]),
                transform(e, [1.0, 2.0, 3.0, 0.0]),
            );
            e.mem.set_u32(t + 0x14, m14);
            e.mem.set_u32(t + 0x18, m18);
            e.mem.set_u32(t, 0x1111);
            e.mem.set_u32(t + 4, 0x2222);
            e.mem.set_u32(t + 8, 0x3333);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0xc, CREATE_POINT);
            e.mem.set_u32(vtable + 0x14, DROP_POINT);
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            e.mem.set_u32(t + 0xc, object);
            let cell = e.mem.alloc(0x10 + 0x30 * 16);
            let records = cell + 0x10;
            e.mem.set_u32(cell, records);
            e.mem.set_u32(cell + 4, 0x7777);
            e.mem.set_u32(t + 0x10, cell);
            let manifold = e.mem.alloc(0x40);
            for (index, entry) in entries.iter().enumerate() {
                let at = manifold + 4 * index as u32;
                e.mem.set_u8(at, entry[0]);
                e.mem.set_u8(at + 1, entry[1]);
                e.mem.set_u16(at + 2, 0x500 + index as u16);
            }
            let counted = entries.iter().filter(|entry| entry[0] <= 6).count();
            e.mem.set_u8(manifold + 0x20, counted as u8);
            e.mem.set_u8(manifold + 0x21, entries.len() as u8);
            e.mem.set_u8(manifold + 0x22, 0xaa);
            store_vec(e, manifold + 0x30, [1.0, 0.0, 0.0, 0.0]);
            e.register_double(PREPARE_QUERY, |_, _| Ret::default());
            let mut next_point = 0x100u32;
            let mode = case.word(0);
            e.register_double(CREATE_POINT, move |e, _| {
                if mode == 4 && next_point == 0x100 {
                    let replacement = e.mem.alloc(0x10 + 0x30 * 16);
                    e.mem.set_u32(replacement, replacement + 0x10);
                    e.mem.set_u32(t + 0x10, replacement);
                }
                next_point += 1;
                Ret {
                    eax: if mode == 3 { 0xffff } else { next_point },
                    ..Ret::default()
                }
            });
            e.register_double(DROP_POINT, |_, _| Ret::default());
            if case.word(0) == 0 {
                e.mem.set_u8(manifold + 0x23, 1);
                e.mem.set_u32(manifold + 0x24, 0x8080_80f4);
            } else if case.word(0) >= 2 {
                store_vec(e, t + 0x60, [1.3, 1.7, 1.1, 0.0]);
                store_vec(e, t + 0x70, [0.7, 0.9, 0.6, 0.0]);
                e.mem.set_f32(t + 0xb0, 0.37);
                store_vec(e, t + 0xc0, [0.3, -0.2, 0.15, 0.0]);
            } else {
                store_vec(e, t + 0xc0, [5.0, -1.0, 1.5, 0.0]);
            }
            args![t, manifold].to_vec()
        })
        .goes_by_address(&[
            0x00d4_0940,
            0x00db_15a0,
            0x004b_4ab0,
            0x00d9_75d0,
            0x00db_0ec0,
            0x00db_0900,
            0x00db_1ed0,
            0x00c7_f700,
            0x00db_0960,
            0x00db_09b0,
        ])
        .run()
        .assert_same();
    }
}
mod hkpballsocketchaindata_chain_jacobian {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpballsocketchaindata_chain_jacobian;
    const CHAIN_JACOBIAN: u32 = 0x00dd_0ad0;

    const JACOBIAN_CURSOR: u32 = 0x00dd_13c0;

    const LINK_JACOBIAN: u32 = 0x00dc_fc00;

    const LOAD_ACCUMULATORS: u32 = 0x00dc_ee70;

    const PREPARE_PASS: u32 = 0x00d6_f2b0;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn hkp_ball_socket_chain_data_build_jacobian() {
        Diff::new(entry!(
            0x00d5_3e80,
            hkpballsocketchaindata_chain_jacobian::hkp_ball_socket_chain_data_build_jacobian(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[2, 3, 4])])
        .goes_by_address(&[0x00dd_0ad0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let router = e.mem.alloc(32);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(PREPARE_PASS, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(JACOBIAN_CURSOR, |_, _| Ret {
                eax: 0x9000,
                ..Ret::default()
            });
            e.register_double(LOAD_ACCUMULATORS, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(LINK_JACOBIAN, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(CHAIN_JACOBIAN, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            let count = case.word(0);
            let this = e.mem.alloc(0x40);
            let pairs = e.mem.alloc(0x20 * count);
            for i in 0..count {
                let pair = pairs + 0x20 * i;
                store_vec(e, pair, [i as f32 + 1.0, 0.0, 1.0, 0.0]);
                store_vec(e, pair + 0x10, [0.0, i as f32 + 1.0, 2.0, 0.0]);
            }
            e.mem.set_u32(this + 0x18, pairs);
            e.mem.set_f32(this + 0x24, 0.5);
            e.mem.set_f32(this + 0x28, 0.25);
            e.mem.set_f32(this + 0x2c, 0.125);
            e.mem.set_u32(this + 0x30, 0x7f80_0001);
            let bodies: Vec<u32> = (0..count)
                .map(|i| {
                    let body = e.mem.alloc(0x130);
                    e.mem.set_u32(body + 0xa4, 100 + i);
                    for row in 0..3 {
                        let mut unit = [0.0f32; 4];
                        unit[row] = 1.0;
                        store_vec(e, body + 0xf0 + 0x10 * row as u32, unit);
                    }
                    store_vec(
                        e,
                        body + 0x120,
                        [i as f32, 2.0 * i as f32, 3.0 * i as f32, 1.0],
                    );
                    body
                })
                .collect();
            let list = e.mem.alloc(4 * count);
            for (i, body) in bodies.iter().enumerate() {
                e.mem.set_u32(list + 4 * i as u32, *body);
            }
            let instance_body = e.mem.alloc(0xb0);
            e.mem.set_u32(instance_body + 0xa4, 40);
            let instance = e.mem.alloc(0x50);
            e.mem.set_u32(instance + 0x14, instance_body);
            e.mem.set_u32(instance + 0x38, list);
            e.mem.set_u32(instance + 0x3c, count);
            let input = e.mem.alloc(0x90);
            for i in 0..0x20 {
                e.mem.set_u32(input + 4 * i, 0x1000 + i);
            }
            e.mem.set_u32(input + 0x30, 1000);
            e.mem.set_u32(input + 0x60, instance);
            e.mem.set_u32(input + 0x64, 7);
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output, 0x5000);

            args![this, input, output].to_vec()
        })
        .goes_by_address(&[
            0x00d6_f2b0,
            0x00dd_13c0,
            0x00c8_5750,
            0x00dc_ee70,
            0x00dc_fc00,
        ])
        .run()
        .assert_same();
    }
}
mod hkpboxboxagent_collection {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxboxagent_collection;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;

    fn body_with_radius(e: &mut Engine, radius: f32) -> u32 {
        let body = e.mem.alloc(0x10);
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(body, shape);
        e.mem.set_f32(shape + 0x2c, radius);
        body
    }

    #[test]
    fn builds_the_agent_when_both_scaled_radii_exceed_the_tolerance() {
        Diff::new(entry!(0x00d4_01d0, hkpboxboxagent_collection::builds_the_agent_when_both_scaled_radii_exceed_the_tolerance(u32, u32, u32, u32) -> u32)).rounded()
            .inputs(&[Input::Of(&[1,2,3])]).setup(|e,case| {
                let tolerance: f32 = if case.word(0) == 3 {
                    f32::from_bits(0x3fbf_e76c)
                } else {
                    1.0
                };

                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sizes = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&sizes);
                e.register_double(ALLOCATE_SLOT_DOUBLE, move |e, a| {
                    log.borrow_mut().push(a[1]);
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                e.map(0x010c_f000, 0x1000);
                e.set_global(0x010c_f200, f64::from_bits(0x3fff_fbe7_6000_0000));
                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, tolerance);
                let fallback = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&fallback);
                e.register_double(0x00da_cc00, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret {
                        eax: 0x4242,
                        ..Ret::default()
                    }
                });
                e.register_double(0x00db_0920, |_, _| Ret::default());
                let (input, _fallback, _sizes) = (input, fallback, sizes);
                let a = body_with_radius(e, 0.75);
                let b = body_with_radius(
                    e,
                    if case.word(0) == 3 {
                        1.0
                    } else {
                        case.word(0) as f32
                    },
                );
                args![a, b, input, 0x7777u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750, 0x00db_0920, 0x00da_cc00])
            .run()
            .assert_same();
    }
}
mod hkpboxmotion_contact {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxmotion_contact;
    use std::rc::Rc;
    type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(super) fn motion(e: &mut Engine, log: &Log) -> u32 {
        e.map(0x0100_0000, 0x0030_0000);
        let table = e.mem.alloc(0x60);
        e.mem.set_u32(table + 0x10, SLOT_INVERSE_MASS);
        e.mem.set_u32(table + 0x50, SLOT_FORCE_AT_POINT);
        e.mem.set_u32(table + 0x54, SLOT_TORQUE);
        for address in [SLOT_INVERSE_MASS, SLOT_FORCE_AT_POINT, SLOT_TORQUE] {
            let sink = Rc::clone(log);
            e.register_double(address, move |e, a| {
                let mut words = a.to_vec();
                if address != SLOT_INVERSE_MASS {
                    words.extend(bits(load_vec(e, a[1])));
                }
                sink.borrow_mut().push((address, words));
                Ret::default()
            });
        }
        let motion = e.mem.alloc(0x100);
        e.mem.set_u32(motion, table);
        store_vec(e, motion + 0x10, [1.0, 2.0, 0.0, 1.0]);
        store_vec(e, motion + 0x20, [0.0, 1.0, 3.0, 2.0]);
        store_vec(e, motion + 0x30, [2.0, 0.0, 1.0, 3.0]);
        store_vec(e, motion + 0x60, [1.0, 1.0, 1.0, 0.0]);
        store_vec(e, motion + 0xc0, [2.0, 3.0, 4.0, 5.0]);
        store_vec(e, motion + 0xd0, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, motion + 0xe0, [5.0, 6.0, 7.0, 8.0]);
        motion
    }

    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }

    const SLOT_FORCE_AT_POINT: u32 = 0x0900_0002;

    const SLOT_INVERSE_MASS: u32 = 0x0900_0001;

    const SLOT_TORQUE: u32 = 0x0900_0003;

    fn bits(v: Vec4) -> [u32; 4] {
        v.map(f32::to_bits)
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

    #[test]
    fn hkp_box_motion_get_projected_point_velocity() {
        Diff::new(entry!(
            0x00d1_eba0,
            hkpboxmotion_contact::hkp_box_motion_get_projected_point_velocity(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .havok_float()
        .inputs(&[Input::Of(&[0, 2, 3, 8])])
        .setup(|e, case| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let (point, normal) = if case.word(0) == 3 {
                e.mem.set_f32(m + 0xcc, 0.333_333_3);
                (
                    vector(e, [0.3, 1.7, 2.1, 0.0]),
                    vector(e, [0.7, -0.3, 1.3, 0.0]),
                )
            } else {
                (
                    vector(e, [case.word(0) as f32, 3.0, 1.0, 0.0]),
                    vector(e, [0.0, 1.0, 2.0, 0.0]),
                )
            };
            let velocity = e.mem.alloc(8);
            let factor = e.mem.alloc(8);
            args![m, point, normal, velocity, factor].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpagentregisterutil_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpagentregisterutil_dispatch;
    const REGISTER_00D2DA20: u32 = 0x00d2_da20;

    const REGISTER_00D2DC70: u32 = 0x00d2_dc70;

    const REGISTER_00D2E6D0: u32 = 0x00d2_e6d0;

    const REGISTER_00D2E760: u32 = 0x00d2_e760;

    const REGISTER_00D2F2C0: u32 = 0x00d2_f2c0;

    const REGISTER_00D314E0: u32 = 0x00d3_14e0;

    const REGISTER_00D321E0: u32 = 0x00d3_21e0;

    const REGISTER_00D331A0: u32 = 0x00d3_31a0;

    const REGISTER_00D346B0: u32 = 0x00d3_46b0;

    const REGISTER_00D362C0: u32 = 0x00d3_62c0;

    const REGISTER_00D367D0: u32 = 0x00d3_67d0;

    const REGISTER_00D36C60: u32 = 0x00d3_6c60;

    const REGISTER_00D377D0: u32 = 0x00d3_77d0;

    const REGISTER_00D389F0: u32 = 0x00d3_89f0;

    const REGISTER_00D39840: u32 = 0x00d3_9840;

    const REGISTER_00D3ABC0: u32 = 0x00d3_abc0;

    const REGISTER_00D3C010: u32 = 0x00d3_c010;

    const REGISTER_00D3CEF0: u32 = 0x00d3_cef0;

    const REGISTER_00D3DCA0: u32 = 0x00d3_dca0;

    const REGISTER_00D3EF70: u32 = 0x00d3_ef70;

    const REGISTER_00D3FD00: u32 = 0x00d3_fd00;

    const REGISTER_00D40130: u32 = 0x00d4_0130;

    const REGISTER_00D40910: u32 = 0x00d4_0910;

    const REGISTER_00D41710: u32 = 0x00d4_1710;

    const REGISTER_00D41F00: u32 = 0x00d4_1f00;

    const REGISTER_00D41FD0: u32 = 0x00d4_1fd0;

    const REGISTER_00D42960: u32 = 0x00d4_2960;

    const REGISTER_00D43120: u32 = 0x00d4_3120;

    const REGISTER_00D44310: u32 = 0x00d4_4310;

    const REGISTER_00D44D50: u32 = 0x00d4_4d50;

    const REGISTER_00D45F80: u32 = 0x00d4_5f80;

    const REGISTER_00D46410: u32 = 0x00d4_6410;

    const SET_FLAG: u32 = 0x00cf_b1e0;

    pub(super) const CALLEES: [u32; 33] = [
        SET_FLAG,
        REGISTER_00D314E0,
        REGISTER_00D2F2C0,
        REGISTER_00D2E6D0,
        REGISTER_00D2DC70,
        REGISTER_00D2DA20,
        REGISTER_00D36C60,
        REGISTER_00D367D0,
        REGISTER_00D362C0,
        REGISTER_00D346B0,
        REGISTER_00D331A0,
        REGISTER_00D321E0,
        REGISTER_00D41FD0,
        REGISTER_00D41F00,
        REGISTER_00D41710,
        REGISTER_00D40910,
        REGISTER_00D40130,
        REGISTER_00D3FD00,
        REGISTER_00D3EF70,
        REGISTER_00D3DCA0,
        REGISTER_00D3CEF0,
        REGISTER_00D3C010,
        REGISTER_00D3ABC0,
        REGISTER_00D39840,
        REGISTER_00D389F0,
        REGISTER_00D377D0,
        REGISTER_00D2E760,
        REGISTER_00D46410,
        REGISTER_00D45F80,
        REGISTER_00D44D50,
        REGISTER_00D44310,
        REGISTER_00D43120,
        REGISTER_00D42960,
    ];

    #[test]
    fn first_group_clears_the_flag_around_the_registrations() {
        Diff::new(entry!(
            0x00cb_fc10,
            hkpagentregisterutil_dispatch::first_group_clears_the_flag_around_the_registrations(
                u32
            )
        ))
        .goes_by_address(&[0x00d3_14e0, REGISTER_00D2E6D0, 0x00d2_da20, 0x00cf_b1e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x1234, 0xabcd])])
        .goes_by_address(&[0x00d2_f2c0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for address in CALLEES {
                e.register_double(address, |_, _| Ret::default());
            }

            args![case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d2_dc70])
        .run()
        .assert_same();
    }

    #[test]
    fn second_group_sets_the_flag_around_two_registrations() {
        Diff::new(entry!(
            0x00cb_fc60,
            hkpagentregisterutil_dispatch::second_group_sets_the_flag_around_two_registrations(u32)
        ))
        .goes_by_address(&[0x00d3_46b0, 0x00d3_31a0, 0x00cf_b1e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x1234, 0xabcd])])
        .goes_by_address(&[0x00d3_6c60, 0x00d3_67d0, 0x00d3_62c0])
        .goes_by_address(&[0x00d3_21e0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for address in CALLEES {
                e.register_double(address, |_, _| Ret::default());
            }

            args![case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn third_group_passes_the_two_extra_words_to_the_second_registration() {
        Diff::new(entry!(0x00cb_fcb0, hkpagentregisterutil_dispatch::third_group_passes_the_two_extra_words_to_the_second_registration(u32)))
            .goes_by_address(&[REGISTER_00D389F0, REGISTER_00D377D0])
            .goes_by_address(&[0x00d4_1710,0x00d4_0910,0x00d4_0130,0x00d3_fd00,0x00d3_cef0,0x00d3_c010,0x00d3_abc0,0x00d3_9840,0x00d4_1fd0]).allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0x1234,0xabcd])]).goes_by_address(&[0x00d4_1f00, REGISTER_00D2E760])
            .goes_by_address(&[0x00d3_ef70])
.goes_by_address(&[0x00d3_dca0])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                for address in CALLEES {
                    e.register_double(address, |_, _| Ret::default());
                }

                args![case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpballsocketchaindata_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpballsocketchaindata_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ATOM_INIT: u32 = 0x00d2_1ce0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn store_bits_16(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, word) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, word);
        }
    }

    const FREE_DOUBLE: u32 = 0x0900_0001;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(super) fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }

    #[test]
    fn push_pair_copies_both_vectors_after_the_last_element() {
        Diff::new(entry!(
            0x00d5_3d30,
            hkpballsocketchaindata_dispatch::push_pair_copies_both_vectors_after_the_last_element(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[8, 0x7f800001])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            log_callees(e, &log, &[FREE_DOUBLE, ATOM_INIT, ARRAY_RESERVE_MORE]);
            let (_log, _) = (log, allocator);
            let this = e.mem.alloc(0x40);
            let data = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x18, data);
            e.mem.set_u32(this + 0x1c, 1);
            e.mem.set_u32(this + 0x20, 4);
            let first = e.mem.alloc(0x10);
            let second = e.mem.alloc(0x10);
            store_bits_16(e, first, [1, 2, 3, 0x7f80_0001]);
            store_bits_16(e, second, [5, 6, 7, case.word(0)]);
            args![this, first, second].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn loaded_constructor_runs_the_atom_init_twice_only_with_the_flag() {
        Diff::new(entry!(0x00d5_3df0, hkpballsocketchaindata_dispatch::loaded_constructor_runs_the_atom_init_twice_only_with_the_flag(Ptr, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0,1])]).goes_by_address(&[0x00d2_1ce0])
            .setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                log_callees(e, &log, &[FREE_DOUBLE, ATOM_INIT, ARRAY_RESERVE_MORE]);
                let (_log, _) = (log, allocator);
                let this = e.mem.alloc(0x60);
                e.mem.set_u32(this + 0x14, 0x77);
                args![this, case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpboxboxmanifold_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxboxmanifold_dispatch;
    use engine_typed::havok::HAVOK;
    const COUNT: u32 = 0x21;

    fn key(e: &mut Engine, a: u8, b: u8) -> u32 {
        let key = e.mem.alloc(8);
        e.mem.set_u8(key, a);
        e.mem.set_u8(key + 1, b);
        e.mem.set_u16(key + 2, 0x5a5a);
        key
    }

    pub(super) fn manifold(e: &mut Engine, ids: &[(u8, u8)]) -> u32 {
        let manifold = e.mem.alloc(0x30);
        for (i, (a, b)) in ids.iter().enumerate() {
            e.mem.set_u8(manifold + 4 * i as u32, *a);
            e.mem.set_u8(manifold + 4 * i as u32 + 1, *b);
            e.mem.set_u16(manifold + 4 * i as u32 + 2, 0x100 + i as u16);
        }
        e.mem.set_u8(manifold + COUNT, ids.len() as u8);
        manifold
    }

    #[test]
    fn hkp_box_box_manifold_find_in_manifold() {
        Diff::new(entry!(0x00db_09b0, hkpboxboxmanifold_dispatch::hkp_box_box_manifold_find_in_manifold(Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[2,3,5])]).setup(|e,case| {
                let m = manifold(e, &[(1, 2), (1, 3), (4, 2)]);
                let found = e.mem.alloc(4);
                let hit = key(e, 1, case.word(0) as u8);
                args![m, found, hit].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpballgun_geometry {
    use super::hkpballsocketchaindata_dispatch::log_callees;
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpballgun_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_ENTITY: u32 = 0x00c9_14d0;

    const BODY_INFO_CONSTRUCT: u32 = 0x00cf_5ea0;

    const BULLET_MASS: u32 = 0x28;

    const BULLET_VALUE: u32 = 0x2c;

    const CALC_VELOCITY: u32 = 0x00e4_63d0;

    const CONSTANT_BODY_A: u32 = 0x0101_3ea4;

    const CONSTANT_BODY_B: u32 = 0x0102_31a8;

    const CONSTANT_RADIUS: u32 = 0x0101_df44;

    const LISTENERS: u32 = 0x14;

    const LISTENER_COUNT: u32 = 0x18;

    const MAX_BULLETS: u32 = 0x30;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MUZZLE_OFFSET: u32 = 0x40;

    const MUZZLE_SPEED: u32 = 0x24;

    const QUEUE: u32 = 0x50;

    const QUEUE_SET_CAPACITY: u32 = 0x00e4_5460;

    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

    const REMOVE_ENTITY: u32 = 0x00c9_1620;

    const RIGID_BODY_CONSTRUCT: u32 = 0x00ca_8c90;

    const SET_SHAPE_MASS_PROPERTIES: u32 = 0x00cf_07a0;

    const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;

    const SPHERE_RADIUS: u32 = 0x20;

    const SWEEP_SPHERE: u32 = 0x00e4_64e0;

    const TARGET_DISTANCE: u32 = 0x0102_226c;

    fn body_in_world(e: &mut Engine, world: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body + 8, world);
        body
    }

    fn fire_setup<'a>(e: &'a mut Engine, bodies: &[u32], max: u32, sweep_result: u32) -> Fire<'a> {
        let (e, log) = setup(e);
        log_callees(
            e,
            &log,
            &[
                BODY_INFO_CONSTRUCT,
                SET_SHAPE_MASS_PROPERTIES,
                REMOVE_ENTITY,
                ADD_ENTITY,
                RELEASE_REFERENCE,
                QUEUE_SET_CAPACITY,
            ],
        );
        e.set_global(TARGET_DISTANCE, 200.0f32);
        e.set_global(CONSTANT_RADIUS, 0.5f32);
        e.set_global(CONSTANT_BODY_A, 0.25f32);
        e.set_global(CONSTANT_BODY_B, 0.75f32);
        let built = Rc::new(RefCell::new(Built::default()));
        let sink = Rc::clone(&log);
        e.register_double(SPHERE_CONSTRUCT, move |e, a| {
            sink.borrow_mut().push((SPHERE_CONSTRUCT, a.to_vec()));
            assert_eq!(e.mem.u16(a[0] + 4), 0x20);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(SWEEP_SPHERE, move |e, a| {
            let mut words = a.to_vec();
            words.extend(bits(load_vec(e, a[1])));
            words.extend(bits(load_vec(e, a[3])));
            sink.borrow_mut().push((SWEEP_SPHERE, words));
            store_vec(e, a[4], SWEEP_HIT);
            Ret {
                eax: sweep_result,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        let seen = Rc::clone(&built);
        e.register_double(CALC_VELOCITY, move |e, a| {
            let mut words = a.to_vec();
            words.extend(bits(load_vec(e, a[0])));
            words.extend(bits(load_vec(e, a[1])));
            sink.borrow_mut().push((CALC_VELOCITY, words));
            seen.borrow_mut().velocity_slot = a[4];
            store_vec(e, a[4], VELOCITY);
            Ret::default()
        });
        let seen = Rc::clone(&built);
        e.register_double(RIGID_BODY_CONSTRUCT, move |e, a| {
            let info = a[1];
            let mut built = seen.borrow_mut();
            built.shape = e.mem.u32(info + 4);
            built.position = bits(load_vec(e, info + 0x10));
            built.velocity = bits(load_vec(e, info + 0x30));
            built.words = [0x90, 0x94, 0x98, 0xa0, 0xa4, 0xb0]
                .map(|offset| e.mem.u32(info + offset))
                .to_vec();
            built
                .words
                .extend([e.mem.u8(info + 0xb4), e.mem.u8(info + 0xb7)].map(u32::from));
            assert_eq!(e.mem.u16(a[0] + 4), 0x220);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let (gun, queue, _) = gun_with_queue(e, 2, 0, bodies);
        e.mem.set_f32(gun + SPHERE_RADIUS, 2.0);
        e.mem.set_f32(gun + MUZZLE_SPEED, 10.0);
        e.mem.set_f32(gun + BULLET_MASS, 3.0);
        e.mem.set_u32(gun + BULLET_VALUE, 0x4000_0001);
        e.mem.set_u32(gun + MAX_BULLETS, max);
        store_vec(e, gun + MUZZLE_OFFSET, [1.0, 2.0, 3.0, 0.0]);
        let matrix = e.mem.alloc(0x40);
        store_vec(e, matrix, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, matrix + 0x30, [10.0, 20.0, 30.0, 0.0]);
        let world = e.mem.alloc(0x40);
        Fire {
            e,
            gun,
            queue,
            matrix,
            world,
        }
    }

    #[derive(Default)]
    struct Built {
        shape: u32,
        position: [u32; 4],
        velocity: [u32; 4],
        words: Vec<u32>,
        velocity_slot: u32,
    }

    struct Fire<'a> {
        e: &'a mut Engine,
        gun: u32,
        queue: u32,
        matrix: u32,
        world: u32,
    }

    const SWEEP_HIT: [f32; 4] = [5.0, 6.0, 7.0, 8.0];

    const VELOCITY: [f32; 4] = [9.0, 8.0, 7.0, 6.0];

    fn bits(v: Vec4) -> [u32; 4] {
        v.map(f32::to_bits)
    }

    pub(super) fn gun_with_queue(
        e: &mut Engine,
        capacity: u32,
        head: u32,
        bodies: &[u32],
    ) -> (u32, u32, u32) {
        let gun = e.mem.alloc(0x60);
        let listeners = e.mem.alloc(8);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, LISTENER_VTABLE);
        e.mem.set_u32(listeners, listener);
        e.mem.set_u32(gun + LISTENERS, listeners);
        e.mem.set_u32(gun + LISTENER_COUNT, 1);
        let queue = e.mem.alloc(0x14);
        let data = e.mem.alloc(4 * capacity);
        e.mem.set_u32(queue, data);
        e.mem.set_u32(queue + 4, capacity);
        e.mem.set_u32(queue + 8, head);
        e.mem
            .set_u32(queue + 0xc, (head + bodies.len() as u32) % capacity);
        e.mem.set_u32(queue + 0x10, bodies.len() as u32);
        for (i, body) in bodies.iter().enumerate() {
            e.mem
                .set_u32(data + 4 * ((head + i as u32) % capacity), *body);
        }
        e.mem.set_u32(gun + QUEUE, queue);
        (gun, queue, listener)
    }

    fn setup(e: &mut Engine) -> (&mut Engine, Log) {
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOC_DOUBLE, move |e, a| {
            sink.borrow_mut().push((ALLOC_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        log_callees(e, &log, &[FREE_DOUBLE, LISTENER_ADDED, LISTENER_REMOVED]);
        let sink = Rc::clone(&log);
        e.register_double(LISTENER_FIRED, move |e, a| {
            let mut words = vec![a[0]];
            words.extend(bits(load_vec(e, a[1])));
            words.extend(bits(load_vec(e, a[2])));
            sink.borrow_mut().push((LISTENER_FIRED, words));
            Ret::default()
        });
        e.put_vtable(
            LISTENER_VTABLE,
            &[0, 0, 0, LISTENER_ADDED, LISTENER_REMOVED, LISTENER_FIRED],
        );
        (e, log)
    }

    const ALLOC_DOUBLE: u32 = 0x0900_0001;

    const FREE_DOUBLE: u32 = 0x0900_0002;

    const LISTENER_ADDED: u32 = 0x0900_0003;

    const LISTENER_FIRED: u32 = 0x0900_0005;

    const LISTENER_REMOVED: u32 = 0x0900_0004;

    const LISTENER_VTABLE: u32 = 0x0100_0100;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_ball_gun_fire_gun() {
        Diff::new(entry!(
            0x00e4_70d0,
            hkpballgun_geometry::hkp_ball_gun_fire_gun(Ptr, u32, Ptr)
        ))
        .rounded()
        .inputs(&[Input::Of(&[0x7777, 0x8888])])
        .goes_by_address(&[0x00cf_5ea0, 0x00cd_8160, 0x00cf_07a0, 0x00ca_8c90])
        .setup(|e, case| {
            let probe = fire_setup(e, &[], 1, 1);
            if case.word(0) == 0x8888 {
                probe.e.mem.set_f32(probe.gun + BULLET_MASS, f32::MAX);
            }
            let oldest = body_in_world(probe.e, case.word(0));
            let queue = probe.queue;
            let data = probe.e.mem.u32(queue);
            probe.e.mem.set_u32(data, oldest);
            probe.e.mem.set_u32(queue + 0xc, 1);
            probe.e.mem.set_u32(queue + 0x10, 1);
            args![probe.gun, probe.world, probe.matrix].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00e4_64e0, 0x00c9_14d0, 0x00c9_1620])
        .run()
        .assert_same();
    }
}
mod hkpboxboxagent_link {
    use super::hkpballsocketchaindata_dispatch::log_callees;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxboxagent_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const CALC_MANIFOLD: u32 = 0x00db_2960;

    const QUERY_CONSTANT: u32 = 0x0101_3ea4;

    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn scene(e: &mut Engine, log: &Log) -> (u32, u32, u32, u32) {
        e.set_global(QUERY_CONSTANT, 0.01f32);
        let body = |e: &mut Engine, radius: f32, half: Vec4, transform: u32| {
            let shape = e.mem.alloc(0x30);
            e.mem.set_f32(shape + 0x10, radius);
            store_vec(e, shape + 0x20, half);
            let body = e.mem.alloc(0x10);
            e.mem.set_u32(body, shape);
            e.mem.set_u32(body + 8, transform);
            body
        };
        let body_a = body(e, 0.5, [1.0, 2.0, 3.0, 4.0], 0x6000);
        let body_b = body(e, 0.25, [5.0, 6.0, 7.0, 8.0], 0x7000);
        let input = e.mem.alloc(0x10);
        e.mem.set_f32(input + 8, 0.125);
        let sink = Rc::clone(log);
        e.register_double(SET_MUL_INVERSE_MUL, move |e, a| {
            sink.borrow_mut().push((SET_MUL_INVERSE_MUL, a.to_vec()));
            for row in 0..4u32 {
                let n = 10.0 * (row + 1) as f32;
                store_vec(e, a[0] + 0x10 * row, [n, n + 1.0, n + 2.0, n + 3.0]);
            }
            Ret::default()
        });
        let collector_table = e.mem.alloc(0x10);
        e.mem.set_u32(collector_table + 4, COLLECTOR_SLOT);
        let collector = e.mem.alloc(8);
        e.mem.set_u32(collector, collector_table);
        log_callees(e, log, &[COLLECTOR_SLOT]);
        (body_a, body_b, input, collector)
    }

    fn snapshot(e: &Engine, query: u32) -> Vec<u32> {
        (0..0x2e).map(|i| e.mem.u32(query + 4 * i)).collect()
    }

    const COLLECTOR_SLOT: u32 = 0x0900_0003;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const CALCULATE_CLOSEST_POINT: u32 = 0x00db_2750;

    const CHECK_INTERSECTION: u32 = 0x00db_0ec0;

    const PREPARE_QUERY: u32 = 0x00d4_0940;

    #[test]
    fn hkp_box_box_agent_process_collision() {
        Diff::new(entry!(
            0x00d4_0280,
            hkpboxboxagent_link::hkp_box_box_agent_process_collision(Ptr, u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 0xabcd])])
        .goes_by_address(&[0x00db_2960])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let records = e.mem.alloc(0x30);
            let stream = e.mem.alloc(0x10);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let (log, _stream) = (log, stream);
            let (body_a, body_b, input, _) = scene(e, &log);
            let record = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&record);
            let sink_log = Rc::clone(&log);
            e.register_double(CALC_MANIFOLD, move |e, a| {
                sink_log.borrow_mut().push((CALC_MANIFOLD, a.to_vec()));
                *sink.borrow_mut() = snapshot(e, a[0]);
                Ret::default()
            });
            let agent = e.mem.alloc(0x40);
            e.mem.set_u32(agent + 8, case.word(0));
            args![agent, body_a, body_b, input, 0x4444u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_box_agent_static_get_closest_points() {
        Diff::new(entry!(
            0x00d4_0470,
            hkpboxboxagent_link::hkp_box_box_agent_static_get_closest_points(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .goes_by_address(&[0x00db_2750])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let records = e.mem.alloc(0x30);
            let stream = e.mem.alloc(0x10);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let (log, _stream) = (log, stream);
            let (body_a, body_b, input, collector) = scene(e, &log);
            let record = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&record);
            let sink_log = Rc::clone(&log);
            let hit = case.word(0) as u8;
            e.register_double(CALCULATE_CLOSEST_POINT, move |e, a| {
                sink_log
                    .borrow_mut()
                    .push((CALCULATE_CLOSEST_POINT, a.to_vec()));
                *sink.borrow_mut() = snapshot(e, a[0]);
                e.mem.set_u8(a[1], hit);
                e.mem.set_u32(a[2], 0xfeed);
                Ret::default()
            });
            let point_bodies = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&point_bodies);
            e.register_double(COLLECTOR_SLOT, move |e, a| {
                *sink.borrow_mut() = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 0x20),
                    e.mem.u32(a[1] + 0x24),
                ];
                Ret::default()
            });
            args![body_a, body_b, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_box_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00d4_06c0,
            hkpboxboxagent_link::hkp_box_box_agent_static_get_penetrations(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .goes_by_address(&[0x00db_0ec0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let records = e.mem.alloc(0x30);
            let stream = e.mem.alloc(0x10);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let (log, _) = (log, stream);
            let (body_a, body_b, input, collector) = scene(e, &log);
            log_callees(e, &log, &[PREPARE_QUERY]);
            let hit = case.word(0);
            e.register_double(CHECK_INTERSECTION, move |_, _| Ret {
                eax: hit,
                ..Ret::default()
            });
            args![body_a, body_b, input, collector].to_vec()
        })
        .goes_by_address(&[0x00d4_0940])
        .run()
        .assert_same();
    }
}
mod hkpallcdpointcollector_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpallcdpointcollector_object;
    use engine_typed::havok::box_contacts::HkpAllCdPointCollector;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CD_BODY_PARENT: u32 = 0x0c;

    const CD_BODY_SHAPE_KEY: u32 = 0x04;

    const HIT_SIZE: u32 = 0x70;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const QUICK_SORT: u32 = 0x009b_2ed0;

    const ROOT_CD_POINT_ASSIGN: u32 = 0x0062_12c0;

    const ALLOCATOR: u32 = 0x0300_0040;

    const ROUTER: u32 = 0x0300_0000;

    fn body(e: &mut Engine, key: u32, parent: u32) -> u32 {
        let b = e.mem.alloc(0x20);
        e.mem.set_u32(b + CD_BODY_SHAPE_KEY, key);
        e.mem.set_u32(b + CD_BODY_PARENT, parent);
        b
    }

    #[test]
    fn hkp_all_cd_point_collector_add_cd_point() {
        Diff::new(entry!(
            0x00ca_b970,
            hkpallcdpointcollector_object::hkp_all_cd_point_collector_add_cd_point(
                Ptr<HkpAllCdPointCollector>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(ROUTER, 0x100);
            e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
            e.register(MEMORY_ROUTER, |_, _| ROUTER.into_ret());

            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let block = e.mem.alloc(4 * HIT_SIZE);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            e.register(QUICK_SORT, |_, _| Ret::default());
            e.register(ROOT_CD_POINT_ASSIGN, |e, a| {
                let bytes = e.mem.bytes(a[1], 8);
                e.mem.write(a[0], &bytes);
                a[0].into_ret()
            });
            let collector = e.new_object::<HkpAllCdPointCollector>();
            let root_a = body(e, 0, 0);
            let mid_a = body(e, 11, root_a);
            let leaf_a = body(e, 10, mid_a);
            let lone_b = body(e, 99, 0);
            let point = e.mem.alloc(0x40);
            for i in 0..8 {
                e.mem.set_u32(point + 4 * i, 0x100 + i);
            }
            e.mem.set_u32(point + 0x20, leaf_a);
            e.mem.set_u32(
                point + 0x24,
                if case.word(0) == 0 { lone_b } else { leaf_a },
            );
            args![collector, Ptr::<()>::new(point)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpballgun_object {
    use super::hkpballgun_geometry::gun_with_queue;
    use super::hkpballsocketchaindata_dispatch::log_callees;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpballgun_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

    const REMOVE_ENTITY: u32 = 0x00c9_1620;

    const ALLOC_DOUBLE: u32 = 0x0900_0001;

    const FREE_DOUBLE: u32 = 0x0900_0002;

    const LISTENER_ADDED: u32 = 0x0900_0003;

    const LISTENER_FIRED: u32 = 0x0900_0005;

    const LISTENER_REMOVED: u32 = 0x0900_0004;

    const LISTENER_VTABLE: u32 = 0x0100_0100;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn bits(v: Vec4) -> [u32; 4] {
        v.map(f32::to_bits)
    }

    fn body_in_world(e: &mut Engine, world: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body + 8, world);
        body
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    #[test]
    fn hkp_ball_gun_reset() {
        Diff::new(entry!(
            0x00e4_6ea0,
            hkpballgun_object::hkp_ball_gun_reset(Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_1620])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
            e.mem.set_u32(vtable + 8, FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ALLOC_DOUBLE, move |e, a| {
                sink.borrow_mut().push((ALLOC_DOUBLE, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            log_callees(e, &log, &[FREE_DOUBLE, LISTENER_ADDED, LISTENER_REMOVED]);
            let sink = Rc::clone(&log);
            e.register_double(LISTENER_FIRED, move |e, a| {
                let mut words = vec![a[0]];
                words.extend(bits(load_vec(e, a[1])));
                words.extend(bits(load_vec(e, a[2])));
                sink.borrow_mut().push((LISTENER_FIRED, words));
                Ret::default()
            });
            e.put_vtable(
                LISTENER_VTABLE,
                &[0, 0, 0, LISTENER_ADDED, LISTENER_REMOVED, LISTENER_FIRED],
            );
            log_callees(e, &log, &[REMOVE_ENTITY, RELEASE_REFERENCE]);
            let first = body_in_world(e, 0x5000);
            let second = body_in_world(e, 0x6000);
            let (gun, _queue, _listener) =
                gun_with_queue(e, 4, 1, &[first, second][..case.word(0) as usize]);
            args![gun, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpballandsocketconstraintdata_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpballandsocketconstraintdata_query;
    use engine_typed::havok::HAVOK;
    const UNLIMITED_IMPULSE: u32 = 0x0104_e138;

    #[test]
    fn hkp_ball_and_socket_constraint_data_get_runtime_info() {
        Diff::new(entry!(0x00d5_4230, hkpballandsocketconstraintdata_query::hkp_ball_and_socket_constraint_data_get_runtime_info(Ptr, u8, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[Input::Of(&[0,1,2,3,4])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        e.mem.set_f64(UNLIMITED_IMPULSE, f64::from(f32::MAX));
        let data = e.mem.alloc(0x50);
        let info = e.mem.alloc(8);
        let _words = |e: &Engine| (e.mem.u32(info), e.mem.u32(info + 4));
        let (impulse, flag, _expected) = [
            (f32::MAX, 0u8, (0, 0)),
            (f32::MAX, 1, (0x18, 3)),
            (f32::MAX, 0x80, (0x18, 3)),
            (10.0, 0, (0x18, 3)),
            (f32::NAN, 0, (0x18, 3)),
        ][case.word(0) as usize];
            e.mem.set_f32(data + 0x44, impulse);
            e.mem.set_u32(info, 0xdead);
            e.mem.set_u32(info + 4, 0xbeef);
args![data, u32::from(flag), info].to_vec()
}).run().assert_same();
    }
}
mod scalar_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::scalar_havok;
    use engine_typed::havok::HAVOK;
    fn record(e: &mut Engine, word: u32) -> u32 {
        let p = e.mem.alloc(0x400);
        for i in 0..0x100 {
            e.mem.set_u32(p + i * 4, word);
        }
        p
    }

    #[test]
    fn hkp_ball_and_socket_constraint_data_set_body_to_notify() {
        Diff::new(entry!(
            0x00d5_41f0,
            scalar_havok::hkp_ball_and_socket_constraint_data_set_body_to_notify(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
    }
}
mod hkpagentmachineutil_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpagentmachineutil_sdk;
    const ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;

    const AGENT_FUNCTION_TABLE: u32 = 0x16cc;

    const AGENT_STRIDE: u32 = 0x50;

    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;

    const SECTOR_SIZE: u32 = 0x200;

    fn fixture(e: &mut Engine) -> (u32, u32) {
        for address in [AGENT_DOUBLE, MANAGER_DOUBLE, ARRAY_DOUBLE, ADD_NORMAL_CHUNK] {
            e.register_double(address, |_, _| Ret::default());
        }
        e.register_double(GET_ALLOCATED_SIZE, |_, a| Ret {
            eax: a[1] + 1000,
            ..Ret::default()
        });
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0xc, MANAGER_DOUBLE);
        e.mem.set_u32(table + 0x14, ARRAY_DOUBLE);
        let collector = e.mem.alloc(0x20);
        e.mem.set_u32(collector, table);
        let dispatcher = e.mem.alloc(0x2000);
        e.mem.set_u32(
            dispatcher + AGENT_FUNCTION_TABLE + u32::from(AGENT_WITH_FUNCTION) * AGENT_STRIDE,
            AGENT_DOUBLE,
        );
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, dispatcher);
        (collector, holder)
    }

    fn nn_machine(e: &mut Engine) -> (u32, u32, u32) {
        let first = e.mem.alloc(SECTOR_SIZE);
        let second = e.mem.alloc(SECTOR_SIZE);
        let layout = [
            (first, [(2u8, 5u8), (3, 5), (4, 6), (12, 5)]),
            (second, [(14, 5), (5, 5), (2, 5), (2, 5)]),
        ];
        for (sector, entries) in layout {
            for (i, (kind, agent)) in entries.into_iter().enumerate() {
                let at = sector + 0x80 * i as u32;
                entry(e, at, kind, agent, 0x80, 0xa000 + at);
            }
        }
        let array = e.mem.alloc(8);
        e.mem.set_u32(array, first);
        e.mem.set_u32(array + 4, second);
        let machine = e.mem.alloc(0x20);
        e.mem.set_u32(machine, 0x100);
        e.mem.set_u32(machine + 4, array);
        e.mem.set_u32(machine + 8, 2);
        e.mem.set_u32(machine + 0xc, 8);
        (machine, first, second)
    }

    const AGENT_DOUBLE: u32 = 0x0900_0010;

    const AGENT_WITH_FUNCTION: u8 = 5;

    const ARRAY_DOUBLE: u32 = 0x0900_0030;

    const MANAGER_DOUBLE: u32 = 0x0900_0020;

    fn entry(e: &mut Engine, entry: u32, kind: u8, agent: u8, size: u8, manager: u32) {
        e.mem.set_u8(entry, kind);
        e.mem.set_u8(entry + 1, agent);
        e.mem.set_u8(entry + 3, size);
        e.mem.set_u32(entry + 8, manager);
    }

    fn one_n_machine(e: &mut Engine, capacity_word: u32) -> (u32, u32) {
        let sector = e.mem.alloc(SECTOR_SIZE);
        e.mem.set_u32(sector, 0xa0);
        let kinds = [2u8, 0, 4, 3, 1];
        for (i, kind) in kinds.into_iter().enumerate() {
            entry(e, sector + 0x10 + 0x20 * i as u32, kind, 5, 0x20, 0);
        }
        let array = e.mem.alloc(8);
        e.mem.set_u32(array, sector);
        let machine = e.mem.alloc(0x10);
        e.mem.set_u32(machine, array);
        e.mem.set_u32(machine + 4, 3);
        e.mem.set_u32(machine + 8, capacity_word);
        (machine, sector)
    }

    #[test]
    fn hkp_agent_machine_util_calc_nn_statistics() {
        Diff::new(entry!(
            0x00d9_7130,
            hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_nn_statistics(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2])])
        .goes_by_address(&[0x00d0_6fb0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (collector, holder) = fixture(e);
            let (machine, _first, _second) = nn_machine(e);
            e.mem.set_u32(machine + 8, case.word(0));
            args![machine, holder, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_agent_machine_util_calc_1n_statistics() {
        Diff::new(entry!(
            0x00d9_7250,
            hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_1n_statistics(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[5, 0x80000005])])
        .goes_by_address(&[0x00d0_6f80, 0x00d0_6fb0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (collector, holder) = fixture(e);
            let (machine, _sector) = one_n_machine(e, case.word(0));
            let _array = e.mem.u32(machine);
            args![machine, holder, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_agent_machine_util_calc_nn_statistics_contact_mgrs_only() {
        Diff::new(entry!(
            0x00d9_7360,
            hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_nn_statistics_contact_mgrs_only(
                u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2])])
        .goes_by_address(&[0x00d0_6f80])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (collector, _) = fixture(e);
            let (machine, _first, _second) = nn_machine(e);
            e.mem.set_u32(machine + 8, case.word(0));
            let _array = e.mem.u32(machine + 4);
            args![machine, collector].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpallrayhitcollector_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpallrayhitcollector_sdk;
    const HIT_SIZE: u32 = 0x60;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SHAPE_KEYS_FROM_CD_BODY: u32 = 0x00cf_0860;

    fn setup(e: &mut Engine, size: u32, capacity: u32) -> (u32, u32, u32, u32) {
        let allocator = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SHAPE_KEYS_FROM_CD_BODY, |_, _| Ret::default());
        let collector = e.mem.alloc(0x40);
        let data = e.mem.alloc(HIT_SIZE * (capacity + 1));
        e.mem.set_u32(collector + 0x10, data);
        e.mem.set_u32(collector + 0x14, size);
        e.mem.set_u32(collector + 0x18, capacity);
        let hit = e.mem.alloc(0x20);
        for (i, bits) in [1.0f32, 2.0, 3.0, 4.0, 0.25]
            .iter()
            .map(|v| v.to_bits())
            .enumerate()
        {
            e.mem.set_u32(hit + 4 * i as u32, bits);
        }
        for (i, word) in [5u32, 6, 7].into_iter().enumerate() {
            e.mem.set_u32(hit + 0x14 + 4 * i as u32, word);
        }
        (allocator, collector, data, hit)
    }

    #[test]
    fn hkp_all_ray_hit_collector_add_ray_hit() {
        Diff::new(entry!(
            0x00c8_5520,
            hkpallrayhitcollector_sdk::hkp_all_ray_hit_collector_add_ray_hit(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cf_0860])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (_, collector, _data, hit) = setup(e, 1, 4);

            let root = e.mem.alloc(0x20);
            let parent = e.mem.alloc(0x20);
            e.mem.set_u32(parent + 0xc, root);
            let body = e.mem.alloc(0x20);
            e.mem
                .set_u32(body + 0xc, if case.word(0) == 0 { 0 } else { parent });
            args![collector, body, hit].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpangulardashpotaction_sdk {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpangulardashpotaction_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ANGLE_THRESHOLD: u32 = 0x0101_7d00;

    const CONJUGATE_MASK: u32 = 0x010c_4c00;

    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;

    const NEGATE_MASK: u32 = 0x010c_44d0;

    const QUATERNION_GET_ANGLE: u32 = 0x00c7_4c20;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const TIME_SCALE: u32 = 0x0101_79e0;

    fn apply_setup(e: &mut Engine, angle: f64) -> (u32, u32, u32, u32, Operands) {
        let operands = Rc::new(RefCell::new(Vec::new()));
        let recorded = Rc::clone(&operands);
        let mut count = 0;
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            recorded.borrow_mut().push(floats(e, a[2]));
            let values: [f32; 4] = if count == 0 {
                [0.5, 1.0, 1.5, 2.0]
            } else {
                [0.25, 0.5, 0.75, 1.0]
            };
            count += 1;
            set_floats(e, a[0], &values);
            Ret::default()
        });
        e.register_double(QUATERNION_GET_ANGLE, move |_, _| Ret {
            st0: angle,
            ..Ret::default()
        });
        e.register_double(ENTITY_ACTIVATE, |_, _| Ret::default());
        e.register_double(IMPULSE_DOUBLE, |_, _| Ret::default());
        e.mem.set_f64(TIME_SCALE, 200.0);
        e.mem.set_f32(ANGLE_THRESHOLD, 0.001);
        for lane in 0..4 {
            e.mem.set_u32(
                CONJUGATE_MASK + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
            e.mem.set_u32(NEGATE_MASK + 4 * lane, 0x8000_0000);
        }
        let table = e.mem.alloc(0x80);
        e.mem.set_u32(table + 0x54, IMPULSE_DOUBLE);
        let mut bodies = [0u32; 2];
        for body in &mut bodies {
            *body = e.mem.alloc(0x200);
            e.mem.set_u32(*body + 0xe0, table);
        }
        set_floats(e, bodies[0] + 0x1c0, &[1.0, 2.0, 3.0, 4.0]);
        set_floats(e, bodies[1] + 0x1c0, &[0.5, 0.5, 0.5, 0.5]);
        let action = e.mem.alloc(0x40);
        e.mem.set_u32(action + 0x18, bodies[0]);
        e.mem.set_u32(action + 0x1c, bodies[1]);
        set_floats(e, action + 0x20, &[9.0, 8.0, 7.0, 6.0]);
        e.mem.set_f32(action + 0x30, 0.5);
        e.mem.set_f32(action + 0x34, 0.25);
        let step = e.mem.alloc(0x10);
        e.mem.set_f32(step + 8, 0.5);
        (action, bodies[0], bodies[1], step, operands)
    }

    const IMPULSE_DOUBLE: u32 = 0x0900_0020;

    type Operands = Rc<RefCell<Vec<[f32; 4]>>>;

    fn floats(e: &Engine, addr: u32) -> [f32; 4] {
        std::array::from_fn(|i| e.mem.f32(addr + 4 * i as u32))
    }

    fn set_floats(e: &mut Engine, addr: u32, values: &[f32]) {
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(addr + 4 * i as u32, *value);
        }
    }

    #[test]
    fn hkp_angular_dashpot_action_apply_action() {
        Diff::new(entry!(
            0x00d4_dcb0,
            hkpangulardashpotaction_sdk::hkp_angular_dashpot_action_apply_action(Ptr, u32)
        ))
        .rounded()
        .goes_by_address(&[0x00c6_6320, 0x00c7_4c20, 0x00c9_c1d0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let angle = if case.word(0) == 3 {
                0.7f64
            } else {
                f64::from(case.word(0)) * 0.5
            };
            let (action, _first, _second, step, _operands) = apply_setup(e, angle);
            if case.word(0) == 3 {
                e.mem.set_f32(step + 8, 0.016_666_7);
                e.mem.set_f32(action + 0x30, 1.333_333_4);
                e.mem.set_f32(action + 0x34, 0.3);
            }
            args![action, step].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpballandsocketconstraintdata_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpballandsocketconstraintdata_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DEFAULT_MAX_LINEAR_IMPULSE: u32 = 0x0104_da48;

    const UFLOAT8_ASSIGN: u32 = 0x00ca_9360;

    #[test]
    fn hkp_ball_and_socket_constraint_data_construct() {
        Diff::new(entry!(0x00d5_4290, hkpballandsocketconstraintdata_sdk::hkp_ball_and_socket_constraint_data_construct(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[Input::Of(&[0,0xffffffff])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        let seen = Rc::new(RefCell::new(Vec::new()));
        let recorded = Rc::clone(&seen);
        e.register_double(UFLOAT8_ASSIGN, move |e, a| {
            recorded.borrow_mut().push(e.mem.f32(a[1]));
            Ret::default()
        });
        e.mem.set_u32(DEFAULT_MAX_LINEAR_IMPULSE, 0x7fa0_0001);
        let data = e.mem.alloc(0x50);
        for offset in (0..0x50).step_by(4) {
            e.mem.set_u32(data + offset, case.word(0));
        }


        let _block = e.next_stack_local(0x20);
args![data].to_vec()
}).goes_by_address(&[0x00ca_9360]).run().assert_same();
    }
}
mod hkpboxboxmanifold_sdk {
    use super::hkpboxboxmanifold_dispatch::manifold;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxboxmanifold_sdk;
    use engine_typed::havok::HAVOK;

    const FLAG: u32 = 0x22;

    #[test]
    fn hkp_box_box_manifold_remove_point() {
        Diff::new(entry!(
            0x00db_0900,
            hkpboxboxmanifold_sdk::hkp_box_box_manifold_remove_point(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let m = manifold(e, &[(1, 2), (3, 4), (5, 6)]);
            e.mem.set_u8(m + FLAG, 1);
            args![m, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpagentregisterutil_service {
    use super::hkpagentregisterutil_dispatch::CALLEES;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpagentregisterutil_service;

    #[test]
    fn hkp_agent_register_util_register_all_agents() {
        Diff::new(entry!(
            0x00cb_fd20,
            hkpagentregisterutil_service::hkp_agent_register_util_register_all_agents(u32)
        ))
        .goes_by_address(&[
            0x00d4_6410,
            0x00d4_4d50,
            0x00cb_fc10,
            0x00cf_b1e0,
            0x00d4_4310,
            0x00cb_fc60,
            0x00d4_2960,
            0x00cb_fcb0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x1234, 0xabcd])])
        .goes_by_address(&[0x00d4_5f80])
        .goes_by_address(&[0x00d4_3120])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for address in CALLEES {
                e.register_double(address, |_, _| Ret::default());
            }

            args![case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpballgun_service {
    use super::hkpballgun_geometry::gun_with_queue;
    use super::hkpballsocketchaindata_dispatch::log_callees;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpballgun_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const BASE_DESTRUCT: u32 = 0x00e4_66e0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

    const REMOVE_ENTITY: u32 = 0x00c9_1620;

    const ALLOC_DOUBLE: u32 = 0x0900_0001;

    const FREE_DOUBLE: u32 = 0x0900_0002;

    const LISTENER_ADDED: u32 = 0x0900_0003;

    const LISTENER_FIRED: u32 = 0x0900_0005;

    const LISTENER_REMOVED: u32 = 0x0900_0004;

    const LISTENER_VTABLE: u32 = 0x0100_0100;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn bits(v: Vec4) -> [u32; 4] {
        v.map(f32::to_bits)
    }

    fn body_in_world(e: &mut Engine, world: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body + 8, world);
        body
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    #[test]
    fn hkp_ball_gun_destruct() {
        Diff::new(entry!(
            0x00e4_7020,
            hkpballgun_service::hkp_ball_gun_destruct(Ptr)
        ))
        .goes_by_address(&[0x00c9_1620, 0x00e4_7390, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
            e.mem.set_u32(vtable + 8, FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ALLOC_DOUBLE, move |e, a| {
                sink.borrow_mut().push((ALLOC_DOUBLE, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            log_callees(e, &log, &[FREE_DOUBLE, LISTENER_ADDED, LISTENER_REMOVED]);
            let sink = Rc::clone(&log);
            e.register_double(LISTENER_FIRED, move |e, a| {
                let mut words = vec![a[0]];
                words.extend(bits(load_vec(e, a[1])));
                words.extend(bits(load_vec(e, a[2])));
                sink.borrow_mut().push((LISTENER_FIRED, words));
                Ret::default()
            });
            e.put_vtable(
                LISTENER_VTABLE,
                &[0, 0, 0, LISTENER_ADDED, LISTENER_REMOVED, LISTENER_FIRED],
            );
            log_callees(e, &log, &[REMOVE_ENTITY, RELEASE_REFERENCE, BASE_DESTRUCT]);
            let in_world = body_in_world(e, 0x7000);
            let loose = body_in_world(e, 0);
            let (gun, queue, _) =
                gun_with_queue(e, 4, 1, &[in_world, loose][..case.word(0) as usize]);
            let _data = e.mem.u32(queue);
            args![gun].to_vec()
        })
        .goes_by_address(&[0x00e4_66e0])
        .run()
        .assert_same();
    }
}
mod hkpallcdbodypaircollector_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpallcdbodypaircollector_state;
    const ARRAY_GROW_ONE: u32 = 0x00c9_0940;

    fn body(e: &mut Engine, depth: u32, marker: u32) -> (u32, u32) {
        let bottom = e.mem.alloc(0x20);
        e.mem.set_u32(bottom + 4, marker);
        let mut top = bottom;
        for _ in 0..depth {
            let parent = e.mem.alloc(0x20);
            e.mem.set_u32(top + 0xc, parent);
            top = parent;
        }
        (bottom, top)
    }

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn hkp_all_cd_body_pair_collector_add_cd_body_pair() {
        Diff::new(entry!(
            0x00cb_7550,
            hkpallcdbodypaircollector_state::hkp_all_cd_body_pair_collector_add_cd_body_pair(
                u32, u32, u32
            )
        ))
        .goes_by_address(&[MEMORY_ROUTER, ARRAY_GROW_ONE])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[1, 4])])
        .setup(|e, case| {
            let size: u32 = 1;
            let capacity = case.word(1);

            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, 0xa110c);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ARRAY_GROW_ONE, |e, a| {
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                let fresh = e.mem.alloc(16 * (size + 4));
                for word in 0..size * 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(fresh + 4 * word, value);
                }
                e.mem.set_u32(a[1], fresh);
                e.mem.set_u32(a[1] + 8, size + 4);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            let data = e.mem.alloc(16 * capacity.max(1));
            // Keep a distinct first pair across relocation and append.
            for word in 0..4 {
                e.mem.set_u32(data + word * 4, 0xabcd_1000 + word);
            }
            e.mem.set_u32(this + 8, data);
            e.mem.set_u32(this + 0xc, size);

            e.mem.set_u32(this + 0x10, capacity | 0x8000_0000);
            let (this, _) = (this, router);
            let (first, _first_root) = body(e, case.word(0), 0x11);
            let (second, _second_root) = body(e, 0, 0x22);
            args![this, first, second].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpboxboxcollisiondetection_sweep {
    use super::hkpboxboxcollisiondetection_box_axes::new_manifold;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxboxcollisiondetection_sweep;
    use std::cell::RefCell;
    use std::rc::Rc;
    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const ABS_MASK: u32 = 0x0101_7d10;

    const ALIGNED_LIMIT: u32 = 0x010d_5378;

    const DIRECTION_LIMIT: u32 = 0x0107_d1b8;

    const DIRECTION_SCALE: u32 = 0x010c_e488;

    const EPSILON: u32 = 0x010c_9300;

    const FOUR: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_1588;

    const LENGTH_FILL: u32 = 0x010d_5360;

    const LENGTH_LIMIT: u32 = 0x010d_5364;

    const MINIMUM_SCALE: u32 = 0x0103_c7c8;

    const MINUS_TWO: u32 = 0x0106_d4c8;

    const NEARLY_ONE: u32 = 0x010d_5370;

    const NEIGHBOUR_MASKS: u32 = 0x010d_5350;

    const SIGN_ROWS: u32 = 0x010d_52d0;

    const SMALL_NEGATIVE: u32 = 0x010d_5368;

    const SMALL_POSITIVE: u32 = 0x0107_18c0;

    const THRESHOLD_SCALE: u32 = 0x0109_8bf8;

    const USED_UP: u32 = 0x0104_e148;

    const X87_SQRT: u32 = 0x00ec_6040;

    const FILLER_BITS: u32 = 0xdbb1_a2bc;

    const USED_UP_BITS: u32 = 0xff7f_ffee;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    const FIND_IN_MANIFOLD: u32 = 0x00db_09b0;

    type Words = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn runs_the_helper_for_the_four_side_combinations() {
        Diff::new(entry!(
            0x00db_1d90,
            hkpboxboxcollisiondetection_sweep::runs_the_helper_for_the_four_side_combinations(
                Ptr, Ptr, u32, u32, u32, u32, Ptr, Ptr, f32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .goes_by_address(&[0x00db_1990])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(LENGTH_LIMIT, f32::from_bits(0x4479_ffff));
            e.mem.set_u32(LENGTH_FILL, FILLER_BITS);
            e.set_global(MINUS_TWO, -2.0f64);
            e.set_global(FOUR, 4.0f64);
            e.set_global(NEARLY_ONE, f64::from_bits(0x3fef_ffff_c000_0000));
            e.set_global(HALF, 0.5f64);
            e.set_global(DIRECTION_SCALE, f64::from_bits(0x3f81_9999_a000_0000));
            e.set_global(DIRECTION_LIMIT, f64::from_bits(0x3fee_6666_6000_0000));
            e.set_global(MINIMUM_SCALE, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(ALIGNED_LIMIT, f64::from_bits(0x3fef_5c29_0000_0000));
            let masks: [u16; 7] = [0x50, 0x30, 0x60, 0x10, 0x20, 0x40, 0x00];
            for (index, word) in masks.into_iter().enumerate() {
                e.mem.set_u16(NEIGHBOUR_MASKS + 2 * index as u32, word);
            }
            e.set_global(THRESHOLD_SCALE, f64::from_bits(0x3fef_f7ce_e000_0000));
            e.mem.set_u32(SMALL_POSITIVE, 0x3727_c5ac);
            e.mem.set_u32(SMALL_NEGATIVE, 0xb727_c5ac);
            e.mem.set_u32(USED_UP, USED_UP_BITS);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            for row in 0..8u32 {
                let sign = |bit: u32| if row & bit != 0 { -1.0 } else { 1.0 };
                store_vec(e, SIGN_ROWS + 0x10 * row, [sign(1), sign(2), sign(4), 0.0]);
            }
            e.register_double(X87_SQRT, |_, a| {
                let mut next = 0;
                Ret {
                    st0: f64::take(a, &mut next).sqrt(),
                    ..Ret::default()
                }
            });

            let keys = Words::default();
            let sink = Rc::clone(&keys);
            e.register_double(FIND_IN_MANIFOLD, move |e, a| {
                sink.borrow_mut().push(vec![
                    u32::from(e.mem.u8(a[2])),
                    u32::from(e.mem.u8(a[2] + 1)),
                ]);
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let a = e.mem.alloc(0x10);
            let b = e.mem.alloc(0x10);
            store_vec(e, a, [-1.0, 2.0, 3.0, 0.0]);
            store_vec(e, b, [1.0, -2.0, 5.0, 0.0]);
            let manifold = new_manifold(e, &[]);

            args![
                Ptr::<()>::new(0x1000),
                Ptr::<()>::new(manifold),
                1,
                2,
                0,
                2,
                Ptr::<()>::new(a),
                Ptr::<()>::new(b),
                case.word(0) as f32 * 0.5
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpboxboxagent3_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxboxagent3_vector;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CALC_MANIFOLD: u32 = 0x00db_2960;

    const SKIN_WIDTH: u32 = 0x0101_3ea4;

    fn box_body(e: &mut Engine, radius: f32, half: [f32; 4]) -> (u32, u32) {
        let shape = e.mem.alloc(0x40);
        e.mem.set_f32(shape + 0x10, radius);
        for (lane, value) in half.into_iter().enumerate() {
            e.mem.set_f32(shape + 0x20 + 4 * lane as u32, value);
        }
        let motion = e.mem.alloc(0x20);
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        (body, motion)
    }

    fn install_manifold(e: &mut Engine) -> Objects {
        let seen: Objects = Rc::default();
        let log = Rc::clone(&seen);
        e.register_double(CALC_MANIFOLD, move |e, a| {
            let words = (0..0x2e).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            log.borrow_mut().push((words, a[1]));
            e.mem.set_u8(a[1] + 0x21, 0x5a);
            Ret::default()
        });
        seen
    }

    fn monitor_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0x40);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }

    type Objects = Rc<RefCell<Vec<(Vec<u32>, u32)>>>;

    pub(super) const MONITOR_SLOT: u32 = 0x0126_835c;

    pub(super) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn hk_box_box_agent3_process() {
        Diff::new(entry!(0x00d3_fe90, hkpboxboxagent3_vector::hk_box_box_agent3_process(Ptr, Ptr, Ptr, u32, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0,0x5757])]).goes_by_address(&[0x00db_2960])
            .setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let _stream = monitor_stream(e);
                let _seen = install_manifold(e);
                e.mem.set_f32(SKIN_WIDTH, 0.01);
                let (a, _motion_a) = box_body(e, 0.5, [1.0, 2.0, 3.0, 4.0]);
                let (b, _motion_b) = box_body(e, 0.25, [10.0, 20.0, 30.0, 40.0]);
                let collision_input = e.mem.alloc(0x20);
                e.mem.set_f32(collision_input + 8, 0.125);
                let input = e.mem.alloc(0x80);
                e.mem.set_u32(input, a);
                e.mem.set_u32(input + 4, b);
                e.mem.set_u32(input + 0xc, collision_input);
                e.mem.set_u32(input + 0x10, 0x4444);
                for word in 8..0x18 {
                    e.mem.set_u32(input + 4 * word, 0x2000 + word);
                }
                let entry = e.mem.alloc(0x40);
                let output = e.mem.alloc(0x80);
                args![input, entry, output, 0u32, case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpboxmotion_vector {
    use super::hkpboxmotion_contact::motion;
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::box_contacts::hkpboxmotion_vector;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn bits(v: Vec4) -> [u32; 4] {
        v.map(f32::to_bits)
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const LOCAL_CLAMP: u32 = 0x0104_da4c;

    const SET_MUL_INVERSE: u32 = 0x00cd_5610;

    const CHANGE_BASIS: u32 = 0x00cd_5880;

    const WORLD_CLAMP: u32 = 0x010c_7200;

    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }

    #[test]
    fn hkp_box_motion_get_inertia_local() {
        Diff::new(entry!(
            0x00d1_e6f0,
            hkpboxmotion_vector::hkp_box_motion_get_inertia_local(Ptr, Ptr)
        ))
        .havok_float()
        .inputs(&[Input::Of(&[1, 2, 4])])
        .setup(|e, case| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            e.mem.set_f32(m + 0xc0, case.word(0) as f32);
            e.set_global(LOCAL_CLAMP, 0.001f32);
            let inertia = if case.word(0) == 4 {
                [0.3, 0.7, 0.0013, 9.0]
            } else {
                [0.5, 0.25, 0.0, 9.0]
            };
            store_vec(e, m + 0xc0, inertia);
            let out = e.mem.alloc(0x30);
            for offset in 0..12 {
                e.mem.set_u32(out + 4 * offset, 0x1234_5678);
            }
            args![m, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_get_inertia_inv_local() {
        Diff::new(entry!(
            0x00d1_e7b0,
            hkpboxmotion_vector::hkp_box_motion_get_inertia_inv_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2, 4])])
        .setup(|e, case| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            e.mem.set_f32(m + 0xc0, case.word(0) as f32);
            e.mem.set_u32(m + 0xc4, 0x7f80_0001);
            let out = e.mem.alloc(0x30);
            for offset in 0..12 {
                e.mem.set_u32(out + 4 * offset, 0x1234_5678);
            }
            args![m, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_get_inertia_inv_world() {
        Diff::new(entry!(
            0x00d1_e850,
            hkpboxmotion_vector::hkp_box_motion_get_inertia_inv_world(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2, 4])])
        .goes_by_address(&[0x00cd_5610])
        .setup(|e, case| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            e.mem.set_f32(m + 0xc0, case.word(0) as f32);
            let sink = Rc::clone(&log);
            e.register_double(SET_MUL_INVERSE, move |e, a| {
                let mut words = a.to_vec();
                for row in 0..3 {
                    words.extend(bits(load_vec(e, a[1] + 0x10 * row)));
                }
                sink.borrow_mut().push((SET_MUL_INVERSE, words));
                Ret::default()
            });
            let out = e.mem.alloc(0x30);
            args![m, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_get_inertia_world() {
        Diff::new(entry!(
            0x00d1_e8c0,
            hkpboxmotion_vector::hkp_box_motion_get_inertia_world(Ptr, Ptr)
        ))
        .rounded()
        .inputs(&[Input::Of(&[1, 2, 3, 4])])
        .goes_by_address(&[0x00cd_5880])
        .setup(|e, case| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            if case.word(0) == 3 {
                e.mem.set_f32(m + 0xc0, 0.3);
                store_vec(e, WORLD_CLAMP, [0.7, 0.3, 1.3, 0.3]);
            } else {
                e.mem.set_f32(m + 0xc0, case.word(0) as f32);
                store_vec(e, WORLD_CLAMP, [0.5, 0.5, 8.0, 0.5]);
            }
            let sink = Rc::clone(&log);
            e.register_double(CHANGE_BASIS, move |_, a| {
                sink.borrow_mut().push((CHANGE_BASIS, a.to_vec()));
                Ret::default()
            });
            let out = e.mem.alloc(0x30);
            args![m, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_apply_force_ov2() {
        Diff::new(entry!(
            0x00d1_e970,
            hkpboxmotion_vector::hkp_box_motion_apply_force_ov2(Ptr, f32, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let force = vector(e, [2.0, 4.0, 6.0, 8.0]);
            args![m, case.word(0) as f32 * 0.5, force, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_motion_apply_torque() {
        Diff::new(entry!(
            0x00d1_e9b0,
            hkpboxmotion_vector::hkp_box_motion_apply_torque(Ptr, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let log: Log = Rc::default();
            let m = motion(e, &log);
            let torque = vector(e, [2.0, 4.0, 6.0, 8.0]);
            args![m, case.word(0) as f32, torque].to_vec()
        })
        .run()
        .assert_same();
    }
}
