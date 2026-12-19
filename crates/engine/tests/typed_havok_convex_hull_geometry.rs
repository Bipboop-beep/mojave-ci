//! Differential fixtures for Havok convex hull geometry.
use engine as _;
mod hkgpconvexhull_forward {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_hull_geometry::hkgpconvexhull_forward;
    use std::cell::RefCell;
    use std::rc::Rc;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ALLMUL: u32 = 0x00ec_c300;

    const ARRAY_REDUCE: u32 = 0x00c9_09d0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ARRAY_SWAP: u32 = 0x00d9_ec10;

    const CONTAINMENT_MATRIX: u32 = 0x0126_a3e0;

    const FTOL: u32 = 0x00ec_62c0;

    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;

    const LOCAL_NO_EFFECT: u32 = 0x00a2_9680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_REMOVE_KEY: u32 = 0x00cb_1fb0;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MATRIX3_ADD_SCALED: u32 = 0x00cd_4d90;

    const MATRIX3_CHANGE_BASIS: u32 = 0x00cd_5880;

    const MATRIX3_DIAGONALIZE: u32 = 0x00cd_56c0;

    const MATRIX3_GET_DETERMINANT: u32 = 0x00cd_51c0;

    const MATRIX3_GET_IDENTITY: u32 = 0x00cd_4b50;

    const MATRIX3_INVERT: u32 = 0x00cd_4f10;

    const MATRIX3_SET_MUL: u32 = 0x00cd_55b0;

    const MATRIX3_SKEW_SYMMETRIC: u32 = 0x00cd_4cc0;

    const MATRIX3_SUB: u32 = 0x00cd_5180;

    const MATRIX3_TRANSPOSE: u32 = 0x00cd_4b60;

    const MATRIX4_MUL_ASSIGN: u32 = 0x00de_8e50;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ROTATION_RENORMALIZE: u32 = 0x00cb_2fc0;

    const ROTATION_SET: u32 = 0x00cb_2d90;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const SUPPORT_BUILD: u32 = 0x00de_dcf0;

    const SUPPORT_QUERY: u32 = 0x00de_a810;

    const VECTOR4_IS_NORMALIZED3: u32 = 0x00c7_f520;

    const X87_SQRT: u32 = 0x00ec_6040;

    fn add(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }

    fn mul(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x * y)
    }

    fn splat(value: f32) -> Vec4 {
        [value; 4]
    }

    fn sub(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x - y)
    }

    fn install_bench(e: &mut Engine) -> Log {
        install_constants(e);
        install_identity(e);
        install_maps(e);
        install_math(e);
        install_counter(e);
        install_support_points(e);
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        let block_log = Rc::clone(&frees);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            block_log.borrow_mut().push((FREE_SLOT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        let free_log = Rc::clone(&frees);
        e.register_double(FREE_ARRAY_SLOT_DOUBLE, move |_, a| {
            free_log
                .borrow_mut()
                .push((FREE_ARRAY_SLOT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4).min(capacity);
            let raw = e.mem.alloc(capacity * element + 16);
            let block = (raw + 15) & !15;
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        }
        e.register_double(ARRAY_RESERVE, |e, a| {
            move_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            move_array(e, a[1], (size * 2).max(4), a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_REDUCE, |e, a| {
            move_array(e, a[1], a[4], a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let mine = e.mem.u32(a[0] + 4 * word);
                let theirs = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, theirs);
                e.mem.set_u32(a[1] + 4 * word, mine);
            }
            Ret::default()
        });
        e.register(VECTOR4_IS_NORMALIZED3, |e, a| {
            let v = load_vec(e, a[0]);
            let squared = f64::from(v[0]) * f64::from(v[0])
                + f64::from(v[1]) * f64::from(v[1])
                + f64::from(v[2]) * f64::from(v[2]);
            let normalised = v.iter().all(|lane| lane.is_finite())
                && (squared - 1.0).abs() < f64::from(f32::from_bits(a[2]));
            e.mem.set_u8(a[1], u8::from(normalised));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| Ret {
            eax: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32,
            ..Ret::default()
        });
        e.register(X87_SQRT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
            ..Ret::default()
        });
        e.register(ALLMUL, |_, a| {
            let product = (u64::from(a[0]) | u64::from(a[1]) << 32)
                .wrapping_mul(u64::from(a[2]) | u64::from(a[3]) << 32);
            Ret {
                eax: product as u32,
                edx: (product >> 32) as u32,
                ..Ret::default()
            }
        });
        frees
    }

    fn pool_with_two_blocks(e: &mut Engine, vertices: bool) -> (u32, u32, u32) {
        let pool = new_pool(e);
        let address = if vertices { 0x00d7_c2a0 } else { 0x00d7_c340 };
        let first = e.call(address, &args![pool]).u32();
        let second = e.call(address, &args![pool]).u32();
        e.mem.set_u32(pool + 0xc, 0x1234);
        e.mem.set_u32(pool + 0x10, 5);
        (pool, first, second)
    }

    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0012;

    const FREE_ARRAY_SLOT_DOUBLE: u32 = 0x0900_0013;

    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    fn install_constants(e: &mut Engine) {
        const WORDS: &[(u32, &[u32])] = &[
            (0x0101_1588, &[0x0000_0000, 0x3fe0_0000]),
            (0x0101_1590, &[0x0000_0000, 0x4000_0000]),
            (0x0101_1d78, &[0]),
            (0x0101_2054, &[0xbf80_0000]),
            (0x0101_2068, &[0x3f80_0000]),
            (0x0101_41cc, &[0x38d1_b717]),
            (0x0101_6248, &[0x3f00_0000]),
            (0x0101_7718, &[0x4040_0000]),
            (0x0101_7d10, &[0x7fff_ffff; 4]),
            (0x0101_a6b0, &[0x0000_0000, 0xbff0_0000]),
            (0x0101_dae8, &[0x8000_0000, 0x3ee4_f8b5]),
            (0x0101_db80, &[0x0000_0000, 0x4010_0000]),
            (0x0102_0758, &[0x0000_0000, 0x4024_0000]),
            (0x0102_295c, &[0xbf00_0000]),
            (0x0102_29c0, &[0x0000_0000, 0x3df0_0000]),
            (0x0102_fc70, &[0x0000_0000, 0x4034_0000]),
            (0x0103_2980, &[0xe000_0000, 0x3f1a_36e2]),
            (0x0103_4208, &[0x0000_0000, 0x4018_0000]),
            (0x0104_da48, &[0x7f7f_ffee, 0x3400_0000]),
            (
                0x0104_e138,
                &[0xc000_0000, 0x47ef_fffd, 0xc000_0000, 0xc7ef_fffd],
            ),
            (0x0104_e148, &[0xff7f_ffee]),
            (0x0106_c288, &[0x33d6_bf95]),
            (0x0106_ea1c, &[0x3f7f_f972]),
            (0x0109_9378, &[0x4f80_0000]),
            (0x0109_9ee0, &[0x6000_0000, 0x3fd5_5555]),
            (0x010c_44d0, &[0x8000_0000; 4]),
            (0x010c_4990, &[0x8000_0000]),
            (0x010c_7160, &[0; 4]),
            (0x010c_7170, &[0x3f80_0000; 4]),
            (0x010c_92e0, &[1, 2, 4, 8]),
            (0x010d_1018, &[0x35a0_0000]),
            (
                0x010d_35e0,
                &[0x0000_0000, 0x4013_580a, 0x6000_0000, 0x3fe5_5555],
            ),
            (
                0x010d_3688,
                &[0x0000_0000, 0xc0c0_0000, 0x45ff_f800, 0xc600_0000],
            ),
            (0x010d_3698, &[0x0000_0000, 0x40bf_ff00]),
            (
                0x010d_36cc,
                &[0x00d7_d1c0, 0x00c9_0350, 0x00c9_0360, 0x00d7_c950],
            ),
            (0x010d_36e0, &[0x00d7_f060, 0x00c9_0350, 0x00c9_0360]),
            (0x010d_37d8, &[0x0000_0000, 0x3eb4_0000]),
            (0x010e_c7f0, &[0x3f80_0000; 4]),
        ];
        for (address, words) in WORDS {
            for (index, word) in words.iter().enumerate() {
                e.mem.set_u32(address + 4 * index as u32, *word);
            }
        }

        for diagonal in 0..4u32 {
            e.mem
                .set_u32(CONTAINMENT_MATRIX + 0x14 * diagonal, 0x3f80_0000);
        }
    }

    fn install_counter(e: &mut Engine) {
        e.register_double(INTERLOCKED_EXCHANGE_ADD, |e, a| {
            let old = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], old.wrapping_add(a[1]));
            Ret {
                eax: old,
                ..Ret::default()
            }
        });
    }

    fn install_identity(e: &mut Engine) {
        let identity = e.mem.alloc(0x30);
        for column in 0..3u32 {
            put_vec(e, identity + 0x10 * column, {
                let mut v = [0.0; 4];
                v[column as usize] = 1.0;
                v
            });
        }
        e.register_double(MATRIX3_GET_IDENTITY, move |_, _| Ret {
            eax: identity,
            ..Ret::default()
        });
    }

    fn install_maps(e: &mut Engine) {
        type Pairs = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;
        let pairs: Pairs = Rc::new(RefCell::new(std::collections::HashMap::new()));
        e.register_double(MAP_RESERVE, |_, _| Ret::default());
        e.register_double(LOCAL_NO_EFFECT, |_, _| Ret::default());
        let insert = Rc::clone(&pairs);
        e.register_double(MAP_INSERT, move |_, a| {
            insert.borrow_mut().insert((a[0], a[2]), a[3]);
            Ret::default()
        });
        let get = Rc::clone(&pairs);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: get.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
            ..Ret::default()
        });
        let remove = Rc::clone(&pairs);
        e.register_double(MAP_REMOVE_KEY, move |_, a| Ret {
            eax: u32::from(remove.borrow_mut().remove(&(a[0], a[1])).is_none()),
            ..Ret::default()
        });
        e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
            pairs.borrow_mut().retain(|(map, _), _| *map != a[0]);
            Ret::default()
        });
    }

    fn install_math(e: &mut Engine) {
        e.mem
            .set_u32(PROFILE_STREAM_AT + 4, PROFILE_STREAM_AT + 0x10);
        e.mem
            .set_u32(PROFILE_STREAM_AT + 0xc, PROFILE_STREAM_AT + 0x10 + 12 * 8);
        e.register(TLS_GET_VALUE, |_, _| Ret {
            eax: PROFILE_STREAM_AT,
            ..Ret::default()
        });
        fn transformed(e: &mut Engine, a: &[u32], translate: bool) -> Ret {
            let position = load_vec(e, a[2]);
            let columns = [0u32, 0x10, 0x20, 0x30].map(|offset| load_vec(e, a[1] + offset));
            let by_y = mul(splat(position[1]), columns[1]);
            let by_x = mul(splat(position[0]), columns[0]);
            let by_z = mul(splat(position[2]), columns[2]);
            let tail = if translate {
                add(by_z, columns[3])
            } else {
                by_z
            };
            let sum = add(add(by_y, by_x), tail);
            store_vec(e, a[0], sum);
            Ret::default()
        }
        e.register(SET_TRANSFORMED_POS, |e, a| transformed(e, a, true));
        e.register(SET_ROTATED_DIR, |e, a| transformed(e, a, false));
        e.register(MATRIX3_INVERT, |e, a| {
            let columns = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[0] + offset));
            let m = |row: usize, column: usize| f64::from(columns[column][row]);
            let determinant = m(0, 0) * (m(1, 1) * m(2, 2) - m(1, 2) * m(2, 1))
                - m(0, 1) * (m(1, 0) * m(2, 2) - m(1, 2) * m(2, 0))
                + m(0, 2) * (m(1, 0) * m(2, 1) - m(1, 1) * m(2, 0));
            if determinant.abs() < f64::from(f32::from_bits(a[1])) {
                return Ret {
                    eax: 1,
                    ..Ret::default()
                };
            }
            let cofactor = |row: usize, column: usize| {
                let (r1, r2) = ((row + 1) % 3, (row + 2) % 3);
                let (c1, c2) = ((column + 1) % 3, (column + 2) % 3);
                m(r1, c1) * m(r2, c2) - m(r1, c2) * m(r2, c1)
            };
            for column in 0..3 {
                let mut inverse = [0.0f32; 4];
                for (row, value) in inverse.iter_mut().take(3).enumerate() {
                    *value = (cofactor(column, row) / determinant) as f32;
                }
                put_vec(e, a[0] + 0x10 * column as u32, inverse);
            }
            Ret::default()
        });
        e.register(MATRIX3_GET_DETERMINANT, |e, a| {
            let columns = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[0] + offset));
            let c = |column: usize, row: usize| columns[column][row];
            let determinant = (c(1, 2) * c(0, 1) - c(0, 2) * c(1, 1)) * c(2, 0)
                + (c(0, 2) * c(2, 1) - c(2, 2) * c(0, 1)) * c(1, 0)
                + (c(2, 2) * c(1, 1) - c(1, 2) * c(2, 1)) * c(0, 0);
            put_vec(e, a[1], [determinant, 0.0, 0.0, 0.0]);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(MATRIX3_SKEW_SYMMETRIC, |e, a| {
            let v = get_vec(e, a[1]);
            put_vec(e, a[0], [0.0, v[2], -v[1], 0.0]);
            put_vec(e, a[0] + 0x10, [-v[2], 0.0, v[0], 0.0]);
            put_vec(e, a[0] + 0x20, [v[1], -v[0], 0.0, 0.0]);
            Ret::default()
        });
        e.register(MATRIX3_SET_MUL, |e, a| {
            let first = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[1] + offset));
            let second = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[2] + offset));
            for (column, b) in second.iter().enumerate() {
                let sum = add(
                    add(mul(splat(b[0]), first[0]), mul(splat(b[1]), first[1])),
                    mul(splat(b[2]), first[2]),
                );
                put_vec(e, a[0] + 0x10 * column as u32, sum);
            }
            Ret::default()
        });
        e.register(MATRIX3_TRANSPOSE, |e, a| {
            for (low, high) in [(1u32, 4u32), (2, 8), (6, 9)] {
                let (first, second) = (a[0] + 4 * low, a[0] + 4 * high);
                let (x, y) = (e.mem.u32(first), e.mem.u32(second));
                e.mem.set_u32(first, y);
                e.mem.set_u32(second, x);
            }
            Ret::default()
        });
        e.register(MATRIX3_SUB, |e, a| {
            for column in 0..3u32 {
                let difference = sub(
                    get_vec(e, a[0] + 0x10 * column),
                    get_vec(e, a[1] + 0x10 * column),
                );
                put_vec(e, a[0] + 0x10 * column, difference);
            }
            Ret::default()
        });
        e.register(MATRIX3_ADD_SCALED, |e, a| {
            let scale = e.mem.f32(a[1]);
            for column in 0..3u32 {
                let sum = add(
                    mul(splat(scale), get_vec(e, a[2] + 0x10 * column)),
                    get_vec(e, a[0] + 0x10 * column),
                );
                put_vec(e, a[0] + 0x10 * column, sum);
            }
            Ret::default()
        });
        e.register(MATRIX3_DIAGONALIZE, |e, a| {
            let diagonal = [
                e.mem.f32(a[0]),
                e.mem.f32(a[0] + 0x14),
                e.mem.f32(a[0] + 0x28),
                0.0,
            ];
            put_vec(e, a[2], diagonal);
            for column in 0..3u32 {
                let mut identity = [0.0; 4];
                identity[column as usize] = 1.0;
                put_vec(e, a[1] + 0x10 * column, identity);
            }
            Ret::default()
        });

        e.register(MATRIX4_MUL_ASSIGN, |e, a| {
            let this = [0u32, 0x10, 0x20, 0x30].map(|offset| get_vec(e, a[0] + offset));
            let other = [0u32, 0x10, 0x20, 0x30].map(|offset| get_vec(e, a[1] + offset));
            for (row, values) in other.iter().enumerate() {
                let mut product = [0.0f32; 4];
                for (column, value) in product.iter_mut().enumerate() {
                    *value = (0..4).map(|k| values[k] * this[k][column]).sum();
                }
                put_vec(e, a[0] + 0x10 * row as u32, product);
            }
            Ret::default()
        });
        e.register(MATRIX3_CHANGE_BASIS, |_, _| Ret::default());
        e.register(ROTATION_RENORMALIZE, |_, _| Ret::default());
        e.register_double(ROTATION_SET, |e, a| {
            for column in 0..3u32 {
                let mut identity = [0.0; 4];
                identity[column as usize] = 1.0;
                put_vec(e, a[0] + 0x10 * column, identity);
            }
            Ret::default()
        });
    }

    fn install_support_points(e: &mut Engine) {
        type Points = Rc<RefCell<Vec<[f32; 4]>>>;
        let points: Points = Rc::new(RefCell::new(Vec::new()));
        let built = Rc::clone(&points);
        e.register_double(SUPPORT_BUILD, move |e, a| {
            let size = e.mem.u32(a[0] + 4);
            let data = e.mem.u32(a[0]);
            *built.borrow_mut() = (0..size)
                .map(|index| get_vec(e, data + 16 * index))
                .collect();
            e.mem.set_u32(a[1] + 4, 1);
            Ret::default()
        });
        e.register_double(SUPPORT_QUERY, move |e, a| {
            let direction = get_vec(e, a[1]);
            let dot =
                |p: &[f32; 4]| p[0] * direction[0] + p[1] * direction[1] + p[2] * direction[2];
            let mut best = points.borrow()[0];
            for point in points.borrow().iter() {
                if dot(point) > dot(&best) {
                    best = *point;
                }
            }
            put_vec(e, a[2], best);
            Ret::default()
        });
    }

    fn new_pool(e: &mut Engine) -> u32 {
        let pool = e.mem.alloc(0x14);
        e.mem.set_u32(pool + 8, 0x8000_0000);
        pool
    }

    const PROFILE_STREAM_AT: u32 = 0x0129_0000;

    fn get_vec(e: &Engine, at: u32) -> [f32; 4] {
        load_vec(e, at)
    }

    fn put_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_vec(e, at, v);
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

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    #[test]
    fn hk_geometry_processing_pool_allocator_vertex_release() {
        Diff::new(entry!(
            0x00d7_adb0,
            hkgpconvexhull_forward::hk_geometry_processing_pool_allocator_vertex_release(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let count_offset = 0x804u32;
            let vertices = true;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, first, second) = pool_with_two_blocks(e, vertices);

            e.mem.set_u32(first + count_offset, 2 - case.word(0));
            e.mem.set_u32(second + count_offset, 1);

            args![pool, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pool_release_counts_down_and_frees_an_empty_block_3() {
        Diff::new(entry!(
            0x00d7_aea0,
            hkgpconvexhull_forward::pool_release_counts_down_and_frees_an_empty_block_3(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let count_offset = 0x904;
            let vertices = false;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, first, second) = pool_with_two_blocks(e, vertices);

            e.mem.set_u32(first + count_offset, 2 - case.word(0));
            e.mem.set_u32(second + count_offset, 1);

            args![pool, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pool_clearing_frees_the_blocks_and_forgets_the_items_1() {
        Diff::new(entry!(
            0x00d7_c200,
            hkgpconvexhull_forward::pool_clearing_frees_the_blocks_and_forgets_the_items_1(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let vertices = true;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, _first, _second) = pool_with_two_blocks(e, vertices);
            e.mem.set_u32(pool + 0x10, 5 - case.word(0));
            args![pool].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn pool_clearing_frees_the_blocks_and_forgets_the_items_2() {
        Diff::new(entry!(
            0x00d7_c250,
            hkgpconvexhull_forward::pool_clearing_frees_the_blocks_and_forgets_the_items_2(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let vertices = false;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, _first, _second) = pool_with_two_blocks(e, vertices);
            e.mem.set_u32(pool + 0x10, 5 - case.word(0));
            args![pool].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn pool_destruction_also_frees_the_block_list_1() {
        Diff::new(entry!(
            0x00d7_c850,
            hkgpconvexhull_forward::pool_destruction_also_frees_the_block_list_1(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let vertices = true;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, _first, _second) = pool_with_two_blocks(e, vertices);
            e.mem.set_u32(pool + 0x10, 5 - case.word(0));
            let _blocks = e.mem.u32(pool);
            args![pool].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn pool_destruction_also_frees_the_block_list_2() {
        Diff::new(entry!(
            0x00d7_c8d0,
            hkgpconvexhull_forward::pool_destruction_also_frees_the_block_list_2(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let vertices = false;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, _first, _second) = pool_with_two_blocks(e, vertices);
            e.mem.set_u32(pool + 0x10, 5 - case.word(0));
            let _blocks = e.mem.u32(pool);
            args![pool].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}
mod hkgpconvexhull_hull_order {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_hull_geometry::hkgpconvexhull_hull_order;
    use engine_typed::havok::convex_hull_geometry::HkgpConvexHullImpl;
    use engine_typed::havok::HAVOK;
    #[test]
    fn sort_node_pointers() {
        Diff::new(entry!(
            0x00d7_a420,
            hkgpconvexhull_hull_order::sort_node_pointers(u32, i32, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            let data = e.mem.alloc(320);
            let centre = e.mem.alloc(16);
            for (i, k) in (0u32..).zip([4i32 + case.word(0) as i32, -2, 7, 4, 0]) {
                let node = e.mem.alloc(64);
                e.mem.set_u32(data + i * 4, node);
                e.mem.set_u32(node + 56, k as u32);
            }
            args![data, 0i32, 4i32, centre].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sort_by_distance() {
        Diff::new(entry!(
            0x00d7_aaf0,
            hkgpconvexhull_hull_order::sort_by_distance(u32, i32, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            let data = e.mem.alloc(320);
            let centre = e.mem.alloc(16);
            for (i, k) in (0u32..).zip([4i32 + case.word(0) as i32, -2, 7, 4, 0]) {
                e.mem.set_f32(data + i * 16, k as f32);
            }
            args![data, 0i32, 4i32, centre].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sort_grid_records() {
        Diff::new(entry!(
            0x00d7_af90,
            hkgpconvexhull_hull_order::sort_grid_records(u32, i32, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            let data = e.mem.alloc(320);
            let centre = e.mem.alloc(16);
            for (i, k) in (0u32..).zip([4i32 + case.word(0) as i32, -2, 7, 4, 0]) {
                e.mem.set_u32(data + i * 64 + 32, k as u32);
                e.mem.set_u32(data + i * 64 + 36, i);
                e.mem.set_f32(data + i * 64 + 44, i as f32);
            }
            args![data, 0i32, 4i32, centre].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sort_weights() {
        Diff::new(entry!(
            0x00d7_b160,
            hkgpconvexhull_hull_order::sort_weights(u32, i32, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            let data = e.mem.alloc(320);
            let centre = e.mem.alloc(16);
            for (i, k) in (0u32..).zip([4i32 + case.word(0) as i32, -2, 7, 4, 0]) {
                e.mem.set_u32(data + i * 12, i);
                e.mem.set_f32(data + i * 12 + 8, k as f32);
            }
            args![data, 0i32, 4i32, centre].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sort_scores() {
        Diff::new(entry!(
            0x00d7_b270,
            hkgpconvexhull_hull_order::sort_scores(u32, i32, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_a6b0, -1.0);
            let data = e.mem.alloc(320);
            let centre = e.mem.alloc(16);
            for (i, k) in (0u32..).zip([4i32 + case.word(0) as i32, -2, 7, 4, 0]) {
                e.mem.set_u32(data + i * 8, i);
                e.mem.set_f32(data + i * 8 + 4, k as f32);
            }
            args![data, 0i32, 4i32, centre].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn contains_hull_point() {
        Diff::new(entry!(
            0x00d7_b330,
            hkgpconvexhull_hull_order::contains_hull_point(
                Ptr<HkgpConvexHullImpl>,
                Ptr,
                u8,
                f32,
            ) -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let hull = e.mem.alloc(0x200);
            let point = e.mem.alloc(16);
            let planes = e.mem.alloc(32);
            e.mem.set_u8(hull + 0x1b5, 1);
            e.mem.set_u32(hull + 0x54, planes);
            e.mem.set_u32(hull + 0x58, 2);
            e.mem.set_f32(planes, -1.0);
            e.mem.set_f32(planes + 16, 1.0);
            e.mem.set_f32(point, 3.0);
            args![hull, point, 1u8, 0.5f32 + case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkgpconvexhull_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_hull_geometry::hkgpconvexhull_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    fn put_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_vec(e, at, v);
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const ALLMUL: u32 = 0x00ec_c300;

    const ARRAY_REDUCE: u32 = 0x00c9_09d0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ARRAY_SWAP: u32 = 0x00d9_ec10;

    const CONTAINMENT_MATRIX: u32 = 0x0126_a3e0;

    const FTOL: u32 = 0x00ec_62c0;

    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;

    const LOCAL_NO_EFFECT: u32 = 0x00a2_9680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_REMOVE_KEY: u32 = 0x00cb_1fb0;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MATRIX3_ADD_SCALED: u32 = 0x00cd_4d90;

    const MATRIX3_CHANGE_BASIS: u32 = 0x00cd_5880;

    const MATRIX3_DIAGONALIZE: u32 = 0x00cd_56c0;

    const MATRIX3_GET_DETERMINANT: u32 = 0x00cd_51c0;

    const MATRIX3_GET_IDENTITY: u32 = 0x00cd_4b50;

    const MATRIX3_INVERT: u32 = 0x00cd_4f10;

    const MATRIX3_SET_MUL: u32 = 0x00cd_55b0;

    const MATRIX3_SKEW_SYMMETRIC: u32 = 0x00cd_4cc0;

    const MATRIX3_SUB: u32 = 0x00cd_5180;

    const MATRIX3_TRANSPOSE: u32 = 0x00cd_4b60;

    const MATRIX4_MUL_ASSIGN: u32 = 0x00de_8e50;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ROTATION_RENORMALIZE: u32 = 0x00cb_2fc0;

    const ROTATION_SET: u32 = 0x00cb_2d90;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const SUPPORT_BUILD: u32 = 0x00de_dcf0;

    const SUPPORT_QUERY: u32 = 0x00de_a810;

    const VECTOR4_IS_NORMALIZED3: u32 = 0x00c7_f520;

    const X87_SQRT: u32 = 0x00ec_6040;

    fn add(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }

    fn mul(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x * y)
    }

    fn splat(value: f32) -> Vec4 {
        [value; 4]
    }

    fn sub(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x - y)
    }

    fn install_bench(e: &mut Engine) -> Log {
        install_constants(e);
        install_identity(e);
        install_maps(e);
        install_math(e);
        install_counter(e);
        install_support_points(e);
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        let block_log = Rc::clone(&frees);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            block_log.borrow_mut().push((FREE_SLOT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        let free_log = Rc::clone(&frees);
        e.register_double(FREE_ARRAY_SLOT_DOUBLE, move |_, a| {
            free_log
                .borrow_mut()
                .push((FREE_ARRAY_SLOT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4).min(capacity);
            let raw = e.mem.alloc(capacity * element + 16);
            let block = (raw + 15) & !15;
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        }
        e.register_double(ARRAY_RESERVE, |e, a| {
            move_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            move_array(e, a[1], (size * 2).max(4), a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_REDUCE, |e, a| {
            move_array(e, a[1], a[4], a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let mine = e.mem.u32(a[0] + 4 * word);
                let theirs = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, theirs);
                e.mem.set_u32(a[1] + 4 * word, mine);
            }
            Ret::default()
        });
        e.register(VECTOR4_IS_NORMALIZED3, |e, a| {
            let v = load_vec(e, a[0]);
            let squared = f64::from(v[0]) * f64::from(v[0])
                + f64::from(v[1]) * f64::from(v[1])
                + f64::from(v[2]) * f64::from(v[2]);
            let normalised = v.iter().all(|lane| lane.is_finite())
                && (squared - 1.0).abs() < f64::from(f32::from_bits(a[2]));
            e.mem.set_u8(a[1], u8::from(normalised));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| Ret {
            eax: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32,
            ..Ret::default()
        });
        e.register(X87_SQRT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
            ..Ret::default()
        });
        e.register(ALLMUL, |_, a| {
            let product = (u64::from(a[0]) | u64::from(a[1]) << 32)
                .wrapping_mul(u64::from(a[2]) | u64::from(a[3]) << 32);
            Ret {
                eax: product as u32,
                edx: (product >> 32) as u32,
                ..Ret::default()
            }
        });
        frees
    }

    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0012;

    const FREE_ARRAY_SLOT_DOUBLE: u32 = 0x0900_0013;

    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn install_constants(e: &mut Engine) {
        const WORDS: &[(u32, &[u32])] = &[
            (0x0101_1588, &[0x0000_0000, 0x3fe0_0000]),
            (0x0101_1590, &[0x0000_0000, 0x4000_0000]),
            (0x0101_1d78, &[0]),
            (0x0101_2054, &[0xbf80_0000]),
            (0x0101_2068, &[0x3f80_0000]),
            (0x0101_41cc, &[0x38d1_b717]),
            (0x0101_6248, &[0x3f00_0000]),
            (0x0101_7718, &[0x4040_0000]),
            (0x0101_7d10, &[0x7fff_ffff; 4]),
            (0x0101_a6b0, &[0x0000_0000, 0xbff0_0000]),
            (0x0101_dae8, &[0x8000_0000, 0x3ee4_f8b5]),
            (0x0101_db80, &[0x0000_0000, 0x4010_0000]),
            (0x0102_0758, &[0x0000_0000, 0x4024_0000]),
            (0x0102_295c, &[0xbf00_0000]),
            (0x0102_29c0, &[0x0000_0000, 0x3df0_0000]),
            (0x0102_fc70, &[0x0000_0000, 0x4034_0000]),
            (0x0103_2980, &[0xe000_0000, 0x3f1a_36e2]),
            (0x0103_4208, &[0x0000_0000, 0x4018_0000]),
            (0x0104_da48, &[0x7f7f_ffee, 0x3400_0000]),
            (
                0x0104_e138,
                &[0xc000_0000, 0x47ef_fffd, 0xc000_0000, 0xc7ef_fffd],
            ),
            (0x0104_e148, &[0xff7f_ffee]),
            (0x0106_c288, &[0x33d6_bf95]),
            (0x0106_ea1c, &[0x3f7f_f972]),
            (0x0109_9378, &[0x4f80_0000]),
            (0x0109_9ee0, &[0x6000_0000, 0x3fd5_5555]),
            (0x010c_44d0, &[0x8000_0000; 4]),
            (0x010c_4990, &[0x8000_0000]),
            (0x010c_7160, &[0; 4]),
            (0x010c_7170, &[0x3f80_0000; 4]),
            (0x010c_92e0, &[1, 2, 4, 8]),
            (0x010d_1018, &[0x35a0_0000]),
            (
                0x010d_35e0,
                &[0x0000_0000, 0x4013_580a, 0x6000_0000, 0x3fe5_5555],
            ),
            (
                0x010d_3688,
                &[0x0000_0000, 0xc0c0_0000, 0x45ff_f800, 0xc600_0000],
            ),
            (0x010d_3698, &[0x0000_0000, 0x40bf_ff00]),
            (
                0x010d_36cc,
                &[0x00d7_d1c0, 0x00c9_0350, 0x00c9_0360, 0x00d7_c950],
            ),
            (0x010d_36e0, &[0x00d7_f060, 0x00c9_0350, 0x00c9_0360]),
            (0x010d_37d8, &[0x0000_0000, 0x3eb4_0000]),
            (0x010e_c7f0, &[0x3f80_0000; 4]),
        ];
        for (address, words) in WORDS {
            for (index, word) in words.iter().enumerate() {
                e.mem.set_u32(address + 4 * index as u32, *word);
            }
        }

        for diagonal in 0..4u32 {
            e.mem
                .set_u32(CONTAINMENT_MATRIX + 0x14 * diagonal, 0x3f80_0000);
        }
    }

    fn install_counter(e: &mut Engine) {
        e.register_double(INTERLOCKED_EXCHANGE_ADD, |e, a| {
            let old = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], old.wrapping_add(a[1]));
            Ret {
                eax: old,
                ..Ret::default()
            }
        });
    }

    fn install_identity(e: &mut Engine) {
        let identity = e.mem.alloc(0x30);
        for column in 0..3u32 {
            put_vec(e, identity + 0x10 * column, {
                let mut v = [0.0; 4];
                v[column as usize] = 1.0;
                v
            });
        }
        e.register_double(MATRIX3_GET_IDENTITY, move |_, _| Ret {
            eax: identity,
            ..Ret::default()
        });
    }

    fn install_maps(e: &mut Engine) {
        type Pairs = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;
        let pairs: Pairs = Rc::new(RefCell::new(std::collections::HashMap::new()));
        e.register_double(MAP_RESERVE, |_, _| Ret::default());
        e.register_double(LOCAL_NO_EFFECT, |_, _| Ret::default());
        let insert = Rc::clone(&pairs);
        e.register_double(MAP_INSERT, move |_, a| {
            insert.borrow_mut().insert((a[0], a[2]), a[3]);
            Ret::default()
        });
        let get = Rc::clone(&pairs);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: get.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
            ..Ret::default()
        });
        let remove = Rc::clone(&pairs);
        e.register_double(MAP_REMOVE_KEY, move |_, a| Ret {
            eax: u32::from(remove.borrow_mut().remove(&(a[0], a[1])).is_none()),
            ..Ret::default()
        });
        e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
            pairs.borrow_mut().retain(|(map, _), _| *map != a[0]);
            Ret::default()
        });
    }

    fn install_math(e: &mut Engine) {
        e.mem
            .set_u32(PROFILE_STREAM_AT + 4, PROFILE_STREAM_AT + 0x10);
        e.mem
            .set_u32(PROFILE_STREAM_AT + 0xc, PROFILE_STREAM_AT + 0x10);
        e.register(TLS_GET_VALUE, |_, _| Ret {
            eax: PROFILE_STREAM_AT,
            ..Ret::default()
        });
        fn transformed(e: &mut Engine, a: &[u32], translate: bool) -> Ret {
            let position = load_vec(e, a[2]);
            let columns = [0u32, 0x10, 0x20, 0x30].map(|offset| load_vec(e, a[1] + offset));
            let by_y = mul(splat(position[1]), columns[1]);
            let by_x = mul(splat(position[0]), columns[0]);
            let by_z = mul(splat(position[2]), columns[2]);
            let tail = if translate {
                add(by_z, columns[3])
            } else {
                by_z
            };
            let sum = add(add(by_y, by_x), tail);
            store_vec(e, a[0], sum);
            Ret::default()
        }
        e.register(SET_TRANSFORMED_POS, |e, a| transformed(e, a, true));
        e.register(SET_ROTATED_DIR, |e, a| transformed(e, a, false));
        e.register(MATRIX3_INVERT, |e, a| {
            let columns = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[0] + offset));
            let m = |row: usize, column: usize| f64::from(columns[column][row]);
            let determinant = m(0, 0) * (m(1, 1) * m(2, 2) - m(1, 2) * m(2, 1))
                - m(0, 1) * (m(1, 0) * m(2, 2) - m(1, 2) * m(2, 0))
                + m(0, 2) * (m(1, 0) * m(2, 1) - m(1, 1) * m(2, 0));
            if determinant.abs() < f64::from(f32::from_bits(a[1])) {
                return Ret {
                    eax: 1,
                    ..Ret::default()
                };
            }
            let cofactor = |row: usize, column: usize| {
                let (r1, r2) = ((row + 1) % 3, (row + 2) % 3);
                let (c1, c2) = ((column + 1) % 3, (column + 2) % 3);
                m(r1, c1) * m(r2, c2) - m(r1, c2) * m(r2, c1)
            };
            for column in 0..3 {
                let mut inverse = [0.0f32; 4];
                for (row, value) in inverse.iter_mut().take(3).enumerate() {
                    *value = (cofactor(column, row) / determinant) as f32;
                }
                put_vec(e, a[0] + 0x10 * column as u32, inverse);
            }
            Ret::default()
        });
        e.register(MATRIX3_GET_DETERMINANT, |e, a| {
            let columns = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[0] + offset));
            let c = |column: usize, row: usize| columns[column][row];
            let determinant = (c(1, 2) * c(0, 1) - c(0, 2) * c(1, 1)) * c(2, 0)
                + (c(0, 2) * c(2, 1) - c(2, 2) * c(0, 1)) * c(1, 0)
                + (c(2, 2) * c(1, 1) - c(1, 2) * c(2, 1)) * c(0, 0);
            put_vec(e, a[1], [determinant, 0.0, 0.0, 0.0]);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(MATRIX3_SKEW_SYMMETRIC, |e, a| {
            let v = get_vec(e, a[1]);
            put_vec(e, a[0], [0.0, v[2], -v[1], 0.0]);
            put_vec(e, a[0] + 0x10, [-v[2], 0.0, v[0], 0.0]);
            put_vec(e, a[0] + 0x20, [v[1], -v[0], 0.0, 0.0]);
            Ret::default()
        });
        e.register(MATRIX3_SET_MUL, |e, a| {
            let first = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[1] + offset));
            let second = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[2] + offset));
            for (column, b) in second.iter().enumerate() {
                let sum = add(
                    add(mul(splat(b[0]), first[0]), mul(splat(b[1]), first[1])),
                    mul(splat(b[2]), first[2]),
                );
                put_vec(e, a[0] + 0x10 * column as u32, sum);
            }
            Ret::default()
        });
        e.register(MATRIX3_TRANSPOSE, |e, a| {
            for (low, high) in [(1u32, 4u32), (2, 8), (6, 9)] {
                let (first, second) = (a[0] + 4 * low, a[0] + 4 * high);
                let (x, y) = (e.mem.u32(first), e.mem.u32(second));
                e.mem.set_u32(first, y);
                e.mem.set_u32(second, x);
            }
            Ret::default()
        });
        e.register(MATRIX3_SUB, |e, a| {
            for column in 0..3u32 {
                let difference = sub(
                    get_vec(e, a[0] + 0x10 * column),
                    get_vec(e, a[1] + 0x10 * column),
                );
                put_vec(e, a[0] + 0x10 * column, difference);
            }
            Ret::default()
        });
        e.register(MATRIX3_ADD_SCALED, |e, a| {
            let scale = e.mem.f32(a[1]);
            for column in 0..3u32 {
                let sum = add(
                    mul(splat(scale), get_vec(e, a[2] + 0x10 * column)),
                    get_vec(e, a[0] + 0x10 * column),
                );
                put_vec(e, a[0] + 0x10 * column, sum);
            }
            Ret::default()
        });
        e.register(MATRIX3_DIAGONALIZE, |e, a| {
            let diagonal = [
                e.mem.f32(a[0]),
                e.mem.f32(a[0] + 0x14),
                e.mem.f32(a[0] + 0x28),
                0.0,
            ];
            put_vec(e, a[2], diagonal);
            for column in 0..3u32 {
                let mut identity = [0.0; 4];
                identity[column as usize] = 1.0;
                put_vec(e, a[1] + 0x10 * column, identity);
            }
            Ret::default()
        });

        e.register(MATRIX4_MUL_ASSIGN, |e, a| {
            let this = [0u32, 0x10, 0x20, 0x30].map(|offset| get_vec(e, a[0] + offset));
            let other = [0u32, 0x10, 0x20, 0x30].map(|offset| get_vec(e, a[1] + offset));
            for (row, source) in other.iter().enumerate() {
                let mut product = [0.0f32; 4];
                for (column, value) in product.iter_mut().enumerate() {
                    *value = (0..4).map(|k| source[k] * this[k][column]).sum();
                }
                put_vec(e, a[0] + 0x10 * row as u32, product);
            }
            Ret::default()
        });
        e.register(MATRIX3_CHANGE_BASIS, |_, _| Ret::default());
        e.register(ROTATION_RENORMALIZE, |_, _| Ret::default());
        e.register_double(ROTATION_SET, |e, a| {
            for column in 0..3u32 {
                let mut identity = [0.0; 4];
                identity[column as usize] = 1.0;
                put_vec(e, a[0] + 0x10 * column, identity);
            }
            Ret::default()
        });
    }

    fn install_support_points(e: &mut Engine) {
        type Points = Rc<RefCell<Vec<[f32; 4]>>>;
        let points: Points = Rc::new(RefCell::new(Vec::new()));
        let built = Rc::clone(&points);
        e.register_double(SUPPORT_BUILD, move |e, a| {
            let size = e.mem.u32(a[0] + 4);
            let data = e.mem.u32(a[0]);
            *built.borrow_mut() = (0..size)
                .map(|index| get_vec(e, data + 16 * index))
                .collect();
            e.mem.set_u32(a[1] + 4, 1);
            Ret::default()
        });
        e.register_double(SUPPORT_QUERY, move |e, a| {
            let direction = get_vec(e, a[1]);
            let dot =
                |p: &[f32; 4]| p[0] * direction[0] + p[1] * direction[1] + p[2] * direction[2];
            let mut best = points.borrow()[0];
            for point in points.borrow().iter() {
                if dot(point) > dot(&best) {
                    best = *point;
                }
            }
            put_vec(e, a[2], best);
            Ret::default()
        });
    }

    const PROFILE_STREAM_AT: u32 = 0x0129_0000;

    fn get_vec(e: &Engine, at: u32) -> [f32; 4] {
        load_vec(e, at)
    }

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }

    fn new_pool(e: &mut Engine) -> u32 {
        let pool = e.mem.alloc(0x14);
        e.mem.set_u32(pool + 8, 0x8000_0000);
        pool
    }

    #[test]
    fn hk_geometry_processing_pool_allocator_vertex_allocate_new_pool() {
        Diff::new(entry!(0x00d7_c2a0, hkgpconvexhull_link::hk_geometry_processing_pool_allocator_vertex_allocate_new_pool(Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = install_bench(e);
        e.mem.set_f32(ZERO_F32, 0.0);
        let _ = log;
        let pool = new_pool(e); e.mem.set_u32(pool+0x10,case.word(0));
args![pool].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_geometry_processing_pool_allocator_triangle_allocate_new_pool() {
        Diff::new(entry!(0x00d7_c340, hkgpconvexhull_link::hk_geometry_processing_pool_allocator_triangle_allocate_new_pool(Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = install_bench(e);
        e.mem.set_f32(ZERO_F32, 0.0);
        let _ = log;
        let pool = new_pool(e); e.mem.set_u32(pool+0x10,case.word(0));
args![pool].to_vec()
}).run().assert_same();
    }
}
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
