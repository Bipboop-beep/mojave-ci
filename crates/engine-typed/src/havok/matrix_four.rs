//! Four-by-four matrix operations and plane intersections.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const MATRIX3_INVERT: u32 = 0x00cd_4f10;

const TOLERANCE: u32 = 0x0104_da4c;

const ZERO: u32 = 0x0101_1d78;

const CONSTANT_VECTOR: u32 = 0x010c_7160;

type Lanes = [f32; 4];

fn load(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("fixed matrix index")))
    })
}

fn store(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("fixed matrix index")),
            *value,
        );
    }
}

fn mul(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}

fn add(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
}

fn sub(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}

fn broadcast(value: f32) -> Lanes {
    [value; 4]
}

// Typed from 00de88a0
pub fn scale_into(e: &mut Engine, this: Ptr, scalar: Ptr, matrix: Ptr) {
    for row in 0..4u32 {
        let factor = load(e, scalar.addr())[0];
        let values = load(e, matrix.addr().wrapping_add(0x10 * row));
        store(
            e,
            this.addr().wrapping_add(0x10 * row),
            engine_core::sse::mulps(broadcast(factor), values),
        );
    }
}

// Typed from 00de8910
pub fn invert_four(e: &mut Engine, this: Ptr, tolerance: f32) -> u32 {
    let base = this.addr();
    let m = |e: &Engine, index: u32| e.mem.u32(base.wrapping_add(4 * index));
    // the 2x2 minors, as stored floats
    let minor = |e: &Engine, a: u32, b: u32, c: u32, d: u32| -> u32 {
        store_float(rounded(
            rounded(x87_load32(m(e, a)) * x87_m32(m(e, b)))
                - rounded(x87_load32(m(e, c)) * x87_m32(m(e, d))),
        ))
    };
    let t20 = minor(e, 0, 5, 1, 4);
    let t28 = minor(e, 9, 0, 1, 8);
    let t18 = minor(e, 0, 13, 1, 12);
    let t14 = minor(e, 9, 4, 8, 5);
    let t10 = minor(e, 13, 4, 12, 5);
    let t0c = minor(e, 8, 13, 12, 9);
    let t08 = minor(e, 7, 2, 6, 3);
    let t00 = minor(e, 11, 2, 3, 10);
    let t04 = minor(e, 15, 2, 14, 3);
    let t2c = minor(e, 11, 6, 7, 10);
    let t24 = minor(e, 15, 6, 14, 7);
    let t1c = minor(e, 15, 10, 14, 11);
    // the names of the x87 stack values and stored temporaries the exe uses
    let (a, b, c, d, ee) = (t1c, t20, t24, t28, t2c);
    let (f, g, h, i, j, k, l) = (t18, t04, t14, t00, t10, t08, t0c);
    let fl = x87_load32;
    let qm = x87_m32;
    // the determinant
    let ab = rounded(fl(a) * fl(b));
    let cd = rounded(fl(c) * fl(d));
    let x1 = rounded(ab - cd);
    let x2 = rounded(x1 + rounded(fl(ee) * qm(f)));
    let x3 = rounded(x2 + rounded(fl(g) * qm(h)));
    let x4 = rounded(x3 - rounded(fl(i) * qm(j)));
    let x5 = rounded(x4 + rounded(fl(k) * qm(l)));
    let det_bits = store_float(x5);
    let det = fl(det_bits);
    let reciprocal_bits = store_float(rounded(1.0 / det));
    let magnitude = fl(store_float(det.abs()));
    let epsilon = fl(tolerance.to_bits());
    if epsilon >= magnitude {
        return 1;
    }
    let n = |index: u32| m(e, index);
    let out: [u32; 16] = [
        store_float(rounded(
            rounded(rounded(fl(a) * qm(n(5))) - rounded(fl(n(9)) * fl(c)))
                + rounded(fl(ee) * qm(n(13))),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(9)) * qm(g)) - rounded(fl(n(1)) * fl(a)))
                - rounded(fl(i) * qm(n(13))),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(1)) * fl(c)) - rounded(fl(g) * qm(n(5))))
                + rounded(fl(k) * qm(n(13))),
        )),
        store_float(rounded(
            rounded(rounded(fl(i) * qm(n(5))) - rounded(fl(n(1)) * fl(ee)))
                - rounded(fl(n(9)) * qm(k)),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(8)) * fl(c)) - rounded(fl(a) * qm(n(4))))
                - rounded(fl(n(12)) * fl(ee)),
        )),
        store_float(rounded(
            rounded(rounded(fl(a) * fl(n(0))) - rounded(fl(n(8)) * fl(g)))
                + rounded(fl(n(12)) * qm(i)),
        )),
        store_float(rounded(
            rounded(rounded(fl(g) * fl(n(4))) - rounded(fl(c) * fl(n(0))))
                - rounded(fl(n(12)) * fl(k)),
        )),
        store_float(rounded(
            rounded(rounded(fl(ee) * fl(n(0))) - rounded(fl(i) * qm(n(4))))
                + rounded(fl(k) * qm(n(8))),
        )),
        store_float(rounded(
            rounded(fl(n(15)) * fl(h))
                + rounded(rounded(fl(n(7)) * fl(l)) - rounded(fl(n(11)) * fl(j))),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(11)) * fl(f)) - rounded(fl(l) * fl(n(3))))
                - rounded(fl(n(15)) * fl(d)),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(3)) * fl(j)) - rounded(fl(n(7)) * fl(f)))
                + rounded(fl(n(15)) * fl(b)),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(7)) * fl(d)) - rounded(fl(n(3)) * fl(h)))
                - rounded(fl(n(11)) * fl(b)),
        )),
        store_float(rounded(
            rounded(rounded(fl(j) * qm(n(10))) - rounded(fl(n(6)) * qm(l)))
                - rounded(fl(n(14)) * fl(h)),
        )),
        store_float(rounded(
            rounded(rounded(fl(n(2)) * qm(l)) - rounded(fl(f) * qm(n(10))))
                + rounded(fl(n(14)) * fl(d)),
        )),
        store_float(rounded(
            rounded(rounded(fl(f) * fl(n(6))) - rounded(fl(j) * fl(n(2))))
                - rounded(fl(n(14)) * fl(b)),
        )),
        store_float(rounded(
            rounded(fl(b) * fl(n(10)))
                + rounded(rounded(fl(h) * qm(n(2))) - rounded(fl(d) * fl(n(6)))),
        )),
    ];
    // the cofactors and the reciprocal go to stack memory, then `00de88a0` scales them into
    // the matrix
    e.with_stack(0x80, |e, frame| {
        let scalar = frame.addr() + 0x30;
        let cofactors = frame.addr() + 0x40;
        store(e, scalar, [f32::from_bits(reciprocal_bits), 0.0, 0.0, 0.0]);
        for (index, bits) in out.iter().enumerate() {
            e.mem.set_u32(
                cofactors + 4 * u32::try_from(index).expect("fixed matrix index"),
                *bits,
            );
        }
        typed_call!(
            FAMILY,
            0x00de_88a0,
            scale_into(e, this, Ptr::new(scalar), Ptr::new(cofactors))
        );
    });
    0
}

// Typed from 00de8c90
pub fn add_four(e: &mut Engine, this: Ptr, other: Ptr) {
    for row in 0..4u32 {
        let mine = load(e, this.addr().wrapping_add(0x10 * row));
        let theirs = load(e, other.addr().wrapping_add(0x10 * row));
        store(e, this.addr().wrapping_add(0x10 * row), add(theirs, mine));
    }
}

// Typed from 00de8ce0
pub fn subtract_four(e: &mut Engine, this: Ptr, other: Ptr) {
    for row in 0..4u32 {
        let theirs = load(e, other.addr().wrapping_add(0x10 * row));
        let mine = load(e, this.addr().wrapping_add(0x10 * row));
        store(e, this.addr().wrapping_add(0x10 * row), sub(mine, theirs));
    }
}

// Typed from 00de8d30
pub fn scale_rows(e: &mut Engine, this: Ptr, scalar: Ptr) {
    for row in 0..4u32 {
        let factor = load(e, scalar.addr())[0];
        let values = load(e, this.addr().wrapping_add(0x10 * row));
        store(
            e,
            this.addr().wrapping_add(0x10 * row),
            engine_core::sse::mulps(broadcast(factor), values),
        );
    }
}

// Typed from 00de8da0
pub fn product_four(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    e.with_stack(0x40, |e, frame| {
        let transposed = frame.addr();
        for row in 0..4u32 {
            let values = load(e, first.addr().wrapping_add(0x10 * row));
            store(e, transposed + 0x10 * row, values);
        }
        typed_call!(
            FAMILY,
            0x00de_87c0,
            super::allocator_tables::initialize_low(e, Ptr::new(transposed))
        );
        for row in 0..4u32 {
            let row_address = second.addr().wrapping_add(0x10 * row);
            for column in 0..4u32 {
                let theirs = load(e, row_address);
                let mine = load(e, transposed + 0x10 * column);
                let products = mul(theirs, mine);
                let swapped = [products[2], products[3], products[0], products[1]];
                let pairs = add(swapped, products);
                let crossed = [pairs[1], pairs[0], pairs[3], pairs[2]];
                let sum = add(crossed, pairs)[0];
                e.mem.set_u32(
                    this.addr().wrapping_add(0x10 * row + 4 * column),
                    x87_quiet_bits(sum.to_bits()),
                );
            }
        }
    });
}

fn inverted_copy(e: &mut Engine, temporary: u32, source: u32) {
    for row in 0..4u32 {
        let values = load(e, source.wrapping_add(0x10 * row));
        store(e, temporary + 0x10 * row, values);
    }
    let tolerance = x87_quiet(e.mem.f32(TOLERANCE));
    typed_call!(
        FAMILY,
        0x00de_8910,
        invert_four(e, Ptr::new(temporary), tolerance)
    );
}

// Typed from 00de9140
pub fn inverse_transform_product(e: &mut Engine, this: Ptr, transform: Ptr, other: Ptr) {
    e.with_stack(0x60, |e, frame| {
        let t = frame.addr();
        inverted_copy(e, t, other.addr());
        let rows: [Lanes; 4] = std::array::from_fn(|row| {
            load(
                e,
                transform
                    .addr()
                    .wrapping_add(0x10 * u32::try_from(row).expect("fixed matrix index")),
            )
        });
        let t_rows: [Lanes; 4] = std::array::from_fn(|row| {
            load(
                e,
                t + 0x10 * u32::try_from(row).expect("fixed matrix index"),
            )
        });
        let xy = |row: usize| {
            add(
                mul(broadcast(t_rows[row][0]), rows[0]),
                mul(broadcast(t_rows[row][1]), rows[1]),
            )
        };
        let z = |row: usize| mul(broadcast(t_rows[row][2]), rows[2]);
        let first = add(xy(0), z(0));
        let second = add(z(1), xy(1));
        let third = add(z(2), xy(2));
        let fourth = add(add(xy(3), z(3)), rows[3]);
        store(e, this.addr(), first);
        store(e, this.addr().wrapping_add(0x10), second);
        store(e, this.addr().wrapping_add(0x20), third);
        store(e, this.addr().wrapping_add(0x30), fourth);
    });
}

// Typed from 00de9270
pub fn product_inverse(e: &mut Engine, this: Ptr, first: Ptr, other: Ptr) {
    e.with_stack(0x60, |e, frame| {
        let t = frame.addr();
        inverted_copy(e, t, other.addr());
        typed_call!(
            FAMILY,
            0x00de_8da0,
            product_four(e, this, first, Ptr::new(t))
        );
    });
}

// Typed from 00de92d0
pub fn intersect_planes(e: &mut Engine, a: Ptr, b: Ptr, c: Ptr, out: Ptr) -> bool {
    e.with_stack(0x60, |e, frame| {
        let f = frame.addr();
        let constant = load(e, CONSTANT_VECTOR)[0];
        let zero = e.mem.f32(ZERO);
        let c_w = load(e, c.addr())[3];
        let for_c = f32::from_bits(x87_quiet_bits((constant - c_w).to_bits()));
        let b_w = load(e, b.addr())[3];
        let for_b = f32::from_bits(x87_quiet_bits((constant - b_w).to_bits()));
        let a_w = load(e, a.addr())[3];
        let for_a = constant - a_w;
        let tolerance = x87_quiet_bits(e.mem.u32(TOLERANCE));
        store(e, f + 0x10, [for_a, for_b, for_c, zero]);
        let rows = [
            [
                load(e, a.addr())[0],
                load(e, b.addr())[0],
                load(e, c.addr())[0],
                zero,
            ],
            [
                load(e, a.addr())[1],
                load(e, b.addr())[1],
                load(e, c.addr())[1],
                zero,
            ],
            [
                load(e, a.addr())[2],
                load(e, b.addr())[2],
                load(e, c.addr())[2],
                zero,
            ],
        ];
        for (index, row) in rows.iter().enumerate() {
            store(
                e,
                f + 0x20 + 0x10 * u32::try_from(index).expect("fixed matrix index"),
                *row,
            );
        }
        let status = e.call(MATRIX3_INVERT, &args![f + 0x20, tolerance]).u32();
        if status != 0 {
            return false;
        }
        let v = load(e, f + 0x10);
        let r0 = load(e, f + 0x20);
        let r1 = load(e, f + 0x30);
        let r2 = load(e, f + 0x40);
        let point = add(
            add(mul(broadcast(v[0]), r0), mul(broadcast(v[1]), r1)),
            mul(broadcast(v[2]), r2),
        );
        store(e, out.addr(), point);
        true
    })
}

fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00de_88a0, scale_into(Ptr, Ptr, Ptr)),
        entry!(0x00de_8910, invert_four(Ptr, f32) -> u32),
        entry!(0x00de_8c90, add_four(Ptr, Ptr)),
        entry!(0x00de_8ce0, subtract_four(Ptr, Ptr)),
        entry!(0x00de_8d30, scale_rows(Ptr, Ptr)),
        entry!(0x00de_8da0, product_four(Ptr, Ptr, Ptr)),
        entry!(0x00de_9140, inverse_transform_product(Ptr, Ptr, Ptr)),
        entry!(0x00de_9270, product_inverse(Ptr, Ptr, Ptr)),
        entry!(0x00de_92d0, intersect_planes(Ptr, Ptr, Ptr, Ptr) -> bool),
    ]
}
