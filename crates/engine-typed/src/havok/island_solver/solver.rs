use crate::crt;
use crate::havok::maths;
use crate::havok::maths::Vec4;
use crate::native::Real;
use engine_core::prelude::*;

use engine_core::typed_call;
const LICENSE_FLAG: u32 = 0x0126_9204;

const ACCUMULATOR_TABLE: u32 = 0x011b_9434;

const STIFF_SPRING_CHAIN: u32 = 0x00d8_93a0;

const BALL_AND_SOCKET_CHAIN: u32 = 0x00d8_9690;

const POWERED_CHAIN: u32 = 0x00d8_a3a0;

const LINEAR: u32 = 0x10;

const ANGULAR: u32 = 0x20;

const INVERSE: u32 = 0x30;

const PSEUDO_LINEAR: u32 = 0x40;

const PSEUDO_ANGULAR: u32 = 0x50;

fn ld(e: &Engine, at: u32) -> Vec4 {
    maths::load(e, at)
}

fn st(e: &mut Engine, at: u32, v: Vec4) {
    maths::store(e, at, v);
}

fn fl(e: &Engine, at: u32) -> f32 {
    e.mem.f32(at)
}

fn add(a: Vec4, b: Vec4) -> Vec4 {
    core::array::from_fn(|lane| a[lane] + b[lane])
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    core::array::from_fn(|lane| a[lane] - b[lane])
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    core::array::from_fn(|lane| a[lane] * b[lane])
}

fn splat(x: f32) -> Vec4 {
    [x; 4]
}

fn hsum(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn max_lane(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}

fn min_lane(a: f32, b: f32) -> f32 {
    if a < b {
        a
    } else {
        b
    }
}

fn x<R: Real>(value: f32) -> R {
    R::load(value.to_bits())
}

fn f<R: Real>(value: R) -> f32 {
    f32::from_bits(value.store())
}

fn velocity(e: &Engine, a: u32, b: u32, lin: u32, ang_a: u32, ang_b: u32) -> f32 {
    let dv = sub(ld(e, a + LINEAR), ld(e, b + LINEAR));
    let angular = add(
        mul(ld(e, b + ANGULAR), ld(e, ang_b)),
        mul(ld(e, a + ANGULAR), ld(e, ang_a)),
    );
    hsum(add(angular, mul(dv, ld(e, lin))))
}

fn angular_velocity(e: &Engine, a: u32, b: u32, ang_a: u32, ang_b: u32) -> f32 {
    hsum(add(
        mul(ld(e, b + ANGULAR), ld(e, ang_b)),
        mul(ld(e, a + ANGULAR), ld(e, ang_a)),
    ))
}

fn apply(e: &mut Engine, a: u32, b: u32, lin: u32, ang_a: u32, ang_b: u32, impulse: f32) {
    apply_split(e, a, b, [lin, lin], ang_a, ang_b, impulse);
}

fn apply_split(
    e: &mut Engine,
    a: u32,
    b: u32,
    lin: [u32; 2],
    ang_a: u32,
    ang_b: u32,
    impulse: f32,
) {
    let s = splat(impulse);
    let share_a = mul(ld(e, a + INVERSE), s);
    let share_b = mul(ld(e, b + INVERSE), s);
    let lin_a = mul(ld(e, lin[0]), splat(share_a[3]));
    let lin_b = mul(ld(e, lin[1]), splat(share_b[3]));
    let v = add(ld(e, a + LINEAR), lin_a);
    st(e, a + LINEAR, v);
    let v = sub(ld(e, b + LINEAR), lin_b);
    st(e, b + LINEAR, v);
    apply_angular_shares(e, a, b, ang_a, ang_b, share_a, share_b);
}

fn apply_angular(e: &mut Engine, a: u32, b: u32, ang_a: u32, ang_b: u32, impulse: f32) {
    let s = splat(impulse);
    let share_a = mul(ld(e, a + INVERSE), s);
    let share_b = mul(ld(e, b + INVERSE), s);
    apply_angular_shares(e, a, b, ang_a, ang_b, share_a, share_b);
}

fn apply_angular_shares(
    e: &mut Engine,
    a: u32,
    b: u32,
    ang_a: u32,
    ang_b: u32,
    share_a: Vec4,
    share_b: Vec4,
) {
    let v = add(ld(e, a + ANGULAR), mul(share_a, ld(e, ang_a)));
    st(e, a + ANGULAR, v);
    let v = add(ld(e, b + ANGULAR), mul(share_b, ld(e, ang_b)));
    st(e, b + ANGULAR, v);
}

fn accumulate(e: &mut Engine, at: u32, value: f32) {
    let sum = fl(e, at) + value;
    e.mem.set_f32(at, sum);
}

struct Solve {
    info: u32,
    elements: u32,
    block: u32,
}

fn select(e: &Engine, elements: u32, record: u32) -> (u32, u32) {
    let index = |offset: u32| u32::from(e.mem.u16(record + offset)) << 7;
    (
        elements.wrapping_add(index(4)),
        elements.wrapping_add(index(6)),
    )
}

fn table(e: &Engine, row: u32) -> u32 {
    let kind = e.mem.i8(row) as u32;
    4 * u32::from(e.mem.u8(ACCUMULATOR_TABLE.wrapping_add(kind)))
}

fn sub_step<R: Real>(e: &mut Engine, solve: &Solve, schema: u32, accumulators: u32) {
    let mut row = schema;
    let mut acc = accumulators;
    if e.mem.u8(row) == 0 {
        return;
    }
    let (mut a, mut b) = select(e, solve.elements, row);
    row += 0x10;
    loop {
        let kind = e.mem.i8(row) as i32 as u32;
        let (size, used) = match kind {
            0 => return,
            1 => {
                (a, b) = select(e, solve.elements, row);
                (0x10, 0)
            }
            2 => (e.mem.u32(row + 4), 0),
            3 => (0x10, 0),
            5 => {
                one_dimensional(e, a, b, row, acc);
                (0x30, table(e, row))
            }
            6 => {
                limited(e, a, b, row, acc);
                (0x30, table(e, row))
            }
            7 => {
                position_corrected::<R>(e, solve, a, b, row, acc);
                (0x40, table(e, row))
            }
            8 => {
                two_limits::<R>(e, a, b, row, acc);
                (0x40, table(e, row))
            }
            9 => {
                friction::<R>(e, a, b, row, acc);
                (0x40, table(e, row))
            }
            10 => {
                motor::<R>(e, solve, a, b, row, acc);
                (0x50, table(e, row))
            }
            11 => {
                split_linear(e, a, b, row, acc);
                (0x40, 4)
            }
            12 => {
                angular(e, a, b, row, acc);
                (0x20, table(e, row))
            }
            13 => {
                angular_limits::<R>(e, solve, a, b, row, acc);
                (0x30, table(e, row))
            }
            14 => {
                angular_friction::<R>(e, a, b, row, acc);
                (0x30, table(e, row))
            }
            15 => {
                angular_motor::<R>(e, solve, a, b, row, acc);
                (0x40, table(e, row))
            }
            16 | 17 => {
                one_sided(e, a, b, row, acc);
                (0x30, table(e, row))
            }
            18 | 19 => {
                two_sided(e, a, b, row, acc);
                (0x30, table(e, row))
            }
            20 | 21 => {
                contact_pair::<R>(e, a, b, row, acc);
                (0x70, 8)
            }
            22 => {
                friction_2d::<R>(e, a, b, row, acc);
                (0x70, 0xc)
            }
            23 => {
                friction_3d::<R>(e, a, b, row, acc);
                (0x90, 0x10)
            }
            24 => {
                angular_friction_2d::<R>(e, a, b, row, acc);
                (0x50, table(e, row))
            }
            25 => {
                let v = ld(e, row);
                st(e, a + INVERSE, v);
                let v = ld(e, row + 0x10);
                st(e, b + INVERSE, v);
                (0x20, 0)
            }
            26 => {
                velocity_change::<R>(e, solve, a, b, row);
                (0x20, 0)
            }
            27 => {
                angular_to_linear(e, a, b, row);
                (0x60, 0)
            }
            29 => {
                chain(e, solve, STIFF_SPRING_CHAIN, row, acc);
                (e.mem.u32(row + 4), 4 * u32::from(e.mem.u16(row + 2)))
            }
            30 => {
                chain(e, solve, BALL_AND_SOCKET_CHAIN, row, acc);
                (e.mem.u32(row + 4), 12 * u32::from(e.mem.u16(row + 2)))
            }
            31 => {
                chain(e, solve, POWERED_CHAIN, row, acc);
                (e.mem.u32(row + 0x10), 24 * u32::from(e.mem.u16(row + 4)))
            }
            _ => panic!("hkSolveConstraints: record type {kind} (INT3 at 00d8f6eb)"),
        };
        row = row.wrapping_add(size);
        acc = acc.wrapping_add(used);
    }
}

fn chain(e: &mut Engine, solve: &Solve, solver: u32, row: u32, acc: u32) {
    e.call(
        solver,
        &args![solve.info, solve.block, solve.elements, row, acc],
    );
}

fn one_dimensional(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = velocity(e, a, b, row, row + 0x10, row + 0x20);
    let impulse = (fl(e, row + 0xc) - s) * fl(e, row + 0x1c);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

fn limited(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = velocity(e, a, b, row, row + 0x10, row + 0x20);
    let candidate = (fl(e, row + 0xc) - s) * fl(e, row + 0x1c);
    let accumulated = fl(e, acc);
    let bound = fl(e, row + 0x2c);
    let low = max_lane((0.0 - bound) - accumulated, candidate);
    let impulse = min_lane(bound - accumulated, low);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

fn one_sided(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = velocity(e, a, b, row, row + 0x10, row + 0x20);
    let candidate = (fl(e, row + 0xc) - s) * fl(e, row + 0x1c);
    let impulse = max_lane(0.0 - fl(e, acc), candidate);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

fn two_sided(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = velocity(e, a, b, row, row + 0x10, row + 0x20);
    let candidate = (fl(e, row + 0xc) - s) * fl(e, row + 0x1c);
    let accumulated = fl(e, acc);
    let low = max_lane(0.0 - accumulated, candidate);
    let impulse = min_lane(fl(e, row + 0x2c) - accumulated, low);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

fn split_linear(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let linear = sub(
        mul(ld(e, row), ld(e, a + LINEAR)),
        mul(ld(e, row + 0x10), ld(e, b + LINEAR)),
    );
    let angular = add(
        mul(ld(e, b + ANGULAR), ld(e, row + 0x30)),
        mul(ld(e, a + ANGULAR), ld(e, row + 0x20)),
    );
    let s = hsum(add(angular, linear));
    let impulse = (fl(e, row + 0xc) - s) * fl(e, row + 0x2c);
    apply_split(e, a, b, [row, row + 0x10], row + 0x20, row + 0x30, impulse);
    accumulate(e, acc, impulse);
}

fn angular(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = angular_velocity(e, a, b, row, row + 0x10);
    let impulse = (fl(e, row + 0x1c) - s) * fl(e, row + 0xc);
    apply_angular(e, a, b, row, row + 0x10, impulse);
    accumulate(e, acc, impulse);
}

fn corrected(factor: f32, relative: Vec4, k: f32, pseudo: Vec4) -> f32 {
    hsum(add(mul(splat(factor), relative), mul(splat(k), pseudo)))
}

fn position_corrected<R: Real>(e: &mut Engine, solve: &Solve, a: u32, b: u32, row: u32, acc: u32) {
    let tau = fl(e, row + 0x30);
    let rhs = fl(e, row + 0xc);
    let factor = fl(e, row + 0x34);
    let dv = sub(
        sub(ld(e, a + LINEAR), ld(e, a + PSEUDO_LINEAR)),
        sub(ld(e, b + LINEAR), ld(e, b + PSEUDO_LINEAR)),
    );
    let relative = add(
        add(
            mul(
                sub(ld(e, b + ANGULAR), ld(e, b + PSEUDO_ANGULAR)),
                ld(e, row + 0x20),
            ),
            mul(
                sub(ld(e, a + ANGULAR), ld(e, a + PSEUDO_ANGULAR)),
                ld(e, row + 0x10),
            ),
        ),
        mul(ld(e, row), dv),
    );
    let pseudo = add(
        add(
            mul(ld(e, b + PSEUDO_ANGULAR), ld(e, row + 0x20)),
            mul(ld(e, a + PSEUDO_ANGULAR), ld(e, row + 0x10)),
        ),
        mul(
            ld(e, row),
            sub(ld(e, a + PSEUDO_LINEAR), ld(e, b + PSEUDO_LINEAR)),
        ),
    );
    let k = f(x::<R>(fl(e, solve.info + 0x40)) * x::<R>(tau));
    let p = corrected(factor, relative, k, pseudo);
    let d = f(x::<R>(tau) * x::<R>(rhs) - x::<R>(p));
    let impulse = d * fl(e, row + 0x1c);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

fn two_limits<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = fl(e, row + 0xc) - velocity(e, a, b, row, row + 0x10, row + 0x20);
    let negated = -fl(e, acc);
    let mass = fl(e, row + 0x1c);
    let first = f(x::<R>(f(x::<R>(s) - x::<R>(fl(e, row + 0x30)))) * x::<R>(mass));
    if negated < first {
        apply(e, a, b, row, row + 0x10, row + 0x20, first);
        accumulate(e, acc, first);
    }
    let second = f(x::<R>(f(x::<R>(s) - x::<R>(fl(e, row + 0x34)))) * x::<R>(mass));
    if second < negated {
        apply(e, a, b, row, row + 0x10, row + 0x20, second);
        accumulate(e, acc, second);
    }
}

fn clamp_friction<R: Real>(e: &mut Engine, impulse: f32, limit: f32, factor_at: u32) -> f32 {
    let size = impulse.abs();
    if limit < size {
        let factor = f(x::<R>(limit) / x::<R>(size));
        e.mem.set_f32(factor_at, factor);
        f(x::<R>(impulse) * x::<R>(factor))
    } else {
        e.mem.set_f32(factor_at, 1.0);
        impulse
    }
}

fn friction<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = fl(e, row + 0xc) - velocity(e, a, b, row, row + 0x10, row + 0x20);
    let impulse = f(x::<R>(fl(e, row + 0x1c)) * x::<R>(s));
    let impulse = clamp_friction::<R>(e, impulse, fl(e, row + 0x30), acc + 4);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

fn angular_friction<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = fl(e, row + 0x1c) - angular_velocity(e, a, b, row, row + 0x10);
    let impulse = f(x::<R>(fl(e, row + 0xc)) * x::<R>(s));
    let impulse = clamp_friction::<R>(e, impulse, fl(e, row + 0x20), acc + 4);
    apply_angular(e, a, b, row, row + 0x10, impulse);
    accumulate(e, acc, impulse);
}

fn motor_bounds<R: Real>(e: &mut Engine, impulse: f32, high: f32, low: f32, factor_at: u32) -> f32 {
    if high < impulse {
        e.mem.set_f32(factor_at, f(x::<R>(high) / x::<R>(impulse)));
        high
    } else if low > impulse {
        e.mem.set_f32(factor_at, f(x::<R>(low) / x::<R>(impulse)));
        low
    } else {
        e.mem.set_f32(factor_at, 1.0);
        impulse
    }
}

fn motor_target<R: Real>(
    e: &mut Engine,
    solve: &Solve,
    acc: u32,
    velocity_at: u32,
    offset_at: u32,
) -> f32 {
    let step = x::<R>(fl(e, velocity_at)) * x::<R>(solve.sub_step_factor(e));
    let position = f(step + x::<R>(fl(e, acc + 8)));
    e.mem.set_f32(acc + 8, position);
    f(x::<R>(fl(e, offset_at)) + x::<R>(position))
}

fn motor<R: Real>(e: &mut Engine, solve: &Solve, a: u32, b: u32, row: u32, acc: u32) {
    let target = motor_target::<R>(e, solve, acc, row + 0x38, row + 0xc);
    let factor = fl(e, row + 0x40);
    let tau = fl(e, row + 0x3c);
    let dv = sub(
        sub(ld(e, a + LINEAR), ld(e, a + PSEUDO_LINEAR)),
        sub(ld(e, b + LINEAR), ld(e, b + PSEUDO_LINEAR)),
    );
    let relative = add(
        add(
            mul(
                sub(ld(e, b + ANGULAR), ld(e, b + PSEUDO_ANGULAR)),
                ld(e, row + 0x20),
            ),
            mul(
                sub(ld(e, a + ANGULAR), ld(e, a + PSEUDO_ANGULAR)),
                ld(e, row + 0x10),
            ),
        ),
        mul(dv, ld(e, row)),
    );
    let pseudo = add(
        add(
            mul(ld(e, b + PSEUDO_ANGULAR), ld(e, row + 0x20)),
            mul(ld(e, a + PSEUDO_ANGULAR), ld(e, row + 0x10)),
        ),
        mul(
            sub(ld(e, a + PSEUDO_LINEAR), ld(e, b + PSEUDO_LINEAR)),
            ld(e, row),
        ),
    );
    let k = f(x::<R>(tau) * x::<R>(fl(e, solve.info + 0x40)));
    let p = corrected(factor, relative, k, pseudo);
    let d = f(x::<R>(tau) * x::<R>(target) - x::<R>(p));
    let impulse = f(x::<R>(fl(e, row + 0x1c)) * x::<R>(d));
    let impulse = motor_bounds::<R>(e, impulse, fl(e, row + 0x30), fl(e, row + 0x34), acc + 4);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

fn angular_limits<R: Real>(e: &mut Engine, solve: &Solve, a: u32, b: u32, row: u32, acc: u32) {
    let tau = fl(e, row + 0x28);
    let rhs = fl(e, row + 0x1c);
    let factor = fl(e, solve.info + 8);
    let relative = add(
        mul(
            sub(ld(e, b + ANGULAR), ld(e, b + PSEUDO_ANGULAR)),
            ld(e, row + 0x10),
        ),
        mul(
            ld(e, row),
            sub(ld(e, a + ANGULAR), ld(e, a + PSEUDO_ANGULAR)),
        ),
    );
    let pseudo = add(
        mul(ld(e, b + PSEUDO_ANGULAR), ld(e, row + 0x10)),
        mul(ld(e, row), ld(e, a + PSEUDO_ANGULAR)),
    );
    let k = f(x::<R>(tau) * x::<R>(fl(e, solve.info + 0x40)));
    let p = corrected(factor, relative, k, pseudo);
    let d = f(x::<R>(tau) * x::<R>(rhs) - x::<R>(p));
    let negated = -fl(e, acc);
    let mass = fl(e, row + 0xc);
    let first = f(x::<R>(f(x::<R>(d) - x::<R>(fl(e, row + 0x20)))) * x::<R>(mass));
    if negated < first {
        apply_angular(e, a, b, row, row + 0x10, first);
        accumulate(e, acc, first);
        return;
    }
    let second = f(x::<R>(f(x::<R>(d) - x::<R>(fl(e, row + 0x24)))) * x::<R>(mass));
    if second < negated {
        apply_angular(e, a, b, row, row + 0x10, second);
        accumulate(e, acc, second);
    }
}

fn angular_motor<R: Real>(e: &mut Engine, solve: &Solve, a: u32, b: u32, row: u32, acc: u32) {
    let target = motor_target::<R>(e, solve, acc, row + 0x28, row + 0x1c);
    let factor = fl(e, row + 0x30);
    let tau = fl(e, row + 0x2c);
    let relative = add(
        mul(
            sub(ld(e, b + ANGULAR), ld(e, b + PSEUDO_ANGULAR)),
            ld(e, row + 0x10),
        ),
        mul(
            sub(ld(e, a + ANGULAR), ld(e, a + PSEUDO_ANGULAR)),
            ld(e, row),
        ),
    );
    let pseudo = add(
        mul(ld(e, b + PSEUDO_ANGULAR), ld(e, row + 0x10)),
        mul(ld(e, a + PSEUDO_ANGULAR), ld(e, row)),
    );
    let k = f(x::<R>(tau) * x::<R>(fl(e, solve.info + 0x40)));
    let p = corrected(factor, relative, k, pseudo);
    let d = f(x::<R>(tau) * x::<R>(target) - x::<R>(p));
    let impulse = f(x::<R>(fl(e, row + 0xc)) * x::<R>(d));
    let impulse = motor_bounds::<R>(e, impulse, fl(e, row + 0x20), fl(e, row + 0x24), acc + 4);
    apply_angular(e, a, b, row, row + 0x10, impulse);
    accumulate(e, acc, impulse);
}

fn contact_pair<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s1 = fl(e, row + 0xc) - velocity(e, a, b, row, row + 0x10, row + 0x20);
    let s2 = fl(e, row + 0x3c) - velocity(e, a, b, row + 0x30, row + 0x40, row + 0x50);
    let (r1, r2) = (x::<R>(s1), x::<R>(s2));
    let shared = x::<R>(fl(e, row + 0x60));
    let first = f(r2 * shared + r1 * x::<R>(fl(e, row + 0x2c)));
    let second = f(r1 * shared + r2 * x::<R>(fl(e, row + 0x5c)));
    let (acc0, acc1) = (fl(e, acc), fl(e, acc + 4));
    if -acc0 < first {
        if -acc1 < second {
            apply(e, a, b, row, row + 0x10, row + 0x20, first);
            accumulate(e, acc, first);
            apply(e, a, b, row + 0x30, row + 0x40, row + 0x50, second);
            accumulate(e, acc + 4, second);
            return;
        }
    } else {
        let alone = f(r2 * x::<R>(fl(e, row + 0x4c)));
        if !matches!(
            (-acc1).partial_cmp(&alone),
            Some(core::cmp::Ordering::Greater | core::cmp::Ordering::Equal)
        ) {
            apply(e, a, b, row + 0x30, row + 0x40, row + 0x50, alone);
            accumulate(e, acc + 4, alone);
            return;
        }
    }
    let impulse = max_lane(0.0 - fl(e, acc), s1 * fl(e, row + 0x1c));
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

fn clamp_pair<R: Real>(
    e: &mut Engine,
    first: f32,
    second: f32,
    limit_squared: f32,
    factor_at: u32,
) -> (f32, f32) {
    let (p, q) = (x::<R>(first), x::<R>(second));
    let sum = f(q * q + p * p);
    if limit_squared < sum {
        let quotient = f(x::<R>(limit_squared) / x::<R>(sum));
        let root = root::<R>(e, quotient);
        e.mem.set_f32(factor_at, root);
        (f(p * x::<R>(root)), f(x::<R>(second) * x::<R>(root)))
    } else {
        e.mem.set_f32(factor_at, 1.0);
        (first, second)
    }
}

fn root<R: Real>(e: &mut Engine, value: f32) -> f32 {
    let wide = x::<R>(value).wide();
    let root = typed_call!(crt::FAMILY, 0x00ec_6040, crt::math::ci_sqrt(e, wide));
    f(R::narrow(root))
}

fn friction_2d<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s1 = fl(e, row + 0xc) - velocity(e, a, b, row, row + 0x10, row + 0x20);
    let s2 = fl(e, row + 0x3c) - velocity(e, a, b, row + 0x30, row + 0x40, row + 0x50);
    let (r1, r2) = (x::<R>(s1), x::<R>(s2));
    let radius = x::<R>(fl(e, row + 0x64));
    let limit_squared = f(radius * radius);
    let shared = x::<R>(fl(e, row + 0x60));
    let first = f(x::<R>(fl(e, row + 0x2c)) * r1 + r2 * shared);
    let second = f(r1 * shared + r2 * x::<R>(fl(e, row + 0x5c)));
    let (first, second) = clamp_pair::<R>(e, first, second, limit_squared, acc + 8);
    apply(e, a, b, row, row + 0x10, row + 0x20, first);
    accumulate(e, acc, first);
    apply(e, a, b, row + 0x30, row + 0x40, row + 0x50, second);
    accumulate(e, acc + 4, second);
}

fn angular_friction_2d<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let radius = x::<R>(fl(e, row + 0x40));
    let limit_squared = f(radius * radius);
    let s1 = fl(e, row + 0x1c) - angular_velocity(e, a, b, row, row + 0x10);
    let first = f(x::<R>(fl(e, row + 0xc)) * x::<R>(s1));
    let s2 = fl(e, row + 0x3c) - angular_velocity(e, a, b, row + 0x20, row + 0x30);
    let second = f(x::<R>(fl(e, row + 0x2c)) * x::<R>(s2));
    let (p, q) = (x::<R>(first), x::<R>(second));
    let sum = f(q * q + p * p);
    let (first, second) = if limit_squared < sum {
        let quotient = f(x::<R>(limit_squared) / x::<R>(sum));
        let root = root::<R>(e, quotient);
        e.mem.set_f32(acc + 8, root);
        (f(x::<R>(root) * p), f(x::<R>(root) * q))
    } else {
        e.mem.set_f32(acc + 8, 1.0);
        (first, second)
    };
    apply_angular(e, a, b, row, row + 0x10, first);
    accumulate(e, acc, first);
    apply_angular(e, a, b, row + 0x20, row + 0x30, second);
    accumulate(e, acc + 4, second);
}

fn friction_3d<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s1 = fl(e, row + 0xc) - velocity(e, a, b, row, row + 0x10, row + 0x20);
    let s2 = fl(e, row + 0x3c) - velocity(e, a, b, row + 0x30, row + 0x40, row + 0x50);
    let s3 = fl(e, row + 0x7c) - angular_velocity(e, a, b, row + 0x60, row + 0x70);
    let (r1, r2) = (x::<R>(s1), x::<R>(s2));
    let mut twist = f(x::<R>(s3) * x::<R>(fl(e, row + 0x6c)));
    let shared = x::<R>(fl(e, row + 0x80));
    let mut first = f(x::<R>(fl(e, row + 0x2c)) * r1 + r2 * shared);
    let mut second = f(r1 * shared + r2 * x::<R>(fl(e, row + 0x5c)));
    let (p, q, t) = (x::<R>(first), x::<R>(second), x::<R>(twist));
    let sum = f((q * q + p * p) + t * t);
    let radius = x::<R>(fl(e, row + 0x84));
    let limit_squared = f(radius * radius);
    if limit_squared < sum {
        let root = root::<R>(e, sum);
        let inverse = f(R::ONE / x::<R>(root));
        let factor = f(x::<R>(inverse) * radius);
        let k = x::<R>(factor);
        first = f(k * p);
        second = f(k * q);
        twist = f(k * t);
        e.mem.set_f32(acc + 0xc, factor);
    } else {
        e.mem.set_f32(acc + 0xc, 1.0);
    }
    let twist = f(x::<R>(fl(e, row + 0x88)) * x::<R>(twist));
    apply(e, a, b, row, row + 0x10, row + 0x20, first);
    accumulate(e, acc, first);
    apply(e, a, b, row + 0x30, row + 0x40, row + 0x50, second);
    accumulate(e, acc + 4, second);
    apply_angular(e, a, b, row + 0x60, row + 0x70, twist);
    accumulate(e, acc + 8, twist);
}

fn velocity_change<R: Real>(e: &mut Engine, solve: &Solve, a: u32, b: u32, row: u32) {
    let word = e.mem.u32(row + 0x10);
    let body = ((a ^ b) & word.wrapping_neg()) ^ a;
    let product = f64::from(fl(e, solve.info + 0x30)) * f64::from(solve.iteration(e));
    let amount = f(R::narrow(product));
    let j = ld(e, row);
    let delta = mul(j, splat(amount));
    let v = add(ld(e, body + LINEAR), j);
    st(e, body + LINEAR, v);
    let v = add(ld(e, body + LINEAR), delta);
    st(e, body + LINEAR, v);
    let v = add(ld(e, body + PSEUDO_LINEAR), delta);
    st(e, body + PSEUDO_LINEAR, v);
}

fn angular_to_linear(e: &mut Engine, a: u32, b: u32, row: u32) {
    let (matrix_a, matrix_b) = (maths::columns(e, row), maths::columns(e, row + 0x30));
    let linear_a = maths::rotate(ld(e, a + ANGULAR), &matrix_a);
    let linear_b = maths::rotate(ld(e, b + ANGULAR), &matrix_b);
    let pseudo_a = maths::rotate(ld(e, a + PSEUDO_ANGULAR), &matrix_a);
    let pseudo_b = maths::rotate(ld(e, b + PSEUDO_ANGULAR), &matrix_b);
    let v = add(ld(e, a + LINEAR), linear_a);
    st(e, a + LINEAR, v);
    let v = add(ld(e, a + PSEUDO_LINEAR), pseudo_a);
    st(e, a + PSEUDO_LINEAR, v);
    let v = add(linear_b, ld(e, b + LINEAR));
    st(e, b + LINEAR, v);
    let v = add(ld(e, b + PSEUDO_LINEAR), pseudo_b);
    st(e, b + PSEUDO_LINEAR, v);
}

fn single_pass(
    e: &mut Engine,
    info: u32,
    schema: u32,
    elements: u32,
    accumulators: u32,
    step: u32,
    factor: f32,
) {
    e.with_stack(0x800, |e, frame| {
        let block = frame.addr() + 0x594;
        e.mem.set_u32(block, step);
        e.mem.set_f32(block + 4, factor);
        let solve = Solve {
            info,
            elements,
            block,
        };
        at_precision!(sub_step::<R>(e, &solve, schema, accumulators));
    });
}

// Typed from 00d8aac0
pub fn solve_step_jacobians(
    e: &mut Engine,
    info: u32,
    schema: u32,
    elements: u32,
    accumulators: u32,
) {
    single_pass(e, info, schema, elements, accumulators, 0, 0.);
}

// Typed from 00d8fb70
pub fn solve_by_steps(
    e: &mut Engine,
    info: u32,
    step: u32,
    selector: u32,
    schema: u32,
    elements: u32,
    accumulators: u32,
) -> u32 {
    if e.mem.u8(LICENSE_FLAG) == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00df_22f0,
            crate::havok::island_solver::hkpsolvercheck_dispatch::hkp_process_flying_colors(
                e,
                crate::word_as(LICENSE_FLAG)
            )
        );
        if e.mem.u8(LICENSE_FLAG) == 0 {
            return 0;
        }
    }
    single_pass(
        e,
        info,
        schema,
        elements,
        accumulators,
        step,
        if selector == 0 { 1. } else { 0. },
    );
    1
}
impl Solve {
    fn iteration(&self, e: &Engine) -> i32 {
        e.mem.i32(self.block)
    }

    fn sub_step_factor(&self, e: &Engine) -> f32 {
        fl(e, self.block + 4)
    }
}
