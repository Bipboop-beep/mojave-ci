use engine_core::prelude::*;
type Vec4 = [f32; 4];

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

// Typed from 00d893a0
pub fn hk_solver_solve_stiff_spring_chain(
    e: &mut Engine,
    solver_info: u32,
    _unused_1: u32,
    bodies: u32,
    chain: u32,
    impulses: u32,
) {
    let count = u32::from(e.mem.u16(chain + 2));
    let jacobians = chain + 0x10;
    let coefficients = chain + 0x10 + 0x30 * count;
    let solutions = chain + 0x14 + 0x3c * count;
    let pairs = chain + 0x14 + 0x40 * count;
    // `FST` of the `FLDZ` the function starts with: T[-1] = 0.
    e.mem.set_f32(solutions - 4, 0.0);
    for index in 0..count {
        let body0 = e.mem.u32(pairs + 4 * index).wrapping_add(bodies);
        let body1 = e.mem.u32(pairs + 4 * index + 4).wrapping_add(bodies);
        let a = x87_quiet(e.mem.f32(chain + 8));
        let b = e.mem.f32(chain + 0xc);
        let row_a = load_vec(e, jacobians + 0x30 * index);
        let row_b = load_vec(e, jacobians + 0x30 * index + 0x10);
        let row_c = load_vec(e, jacobians + 0x30 * index + 0x20);
        let angular1 = sub(load_vec(e, body1 + 0x20), load_vec(e, body1 + 0x50));
        let angular0 = sub(load_vec(e, body0 + 0x20), load_vec(e, body0 + 0x50));
        let weighted = add_lanes(mul(angular1, row_c), mul(angular0, row_b));
        let linear1 = sub(load_vec(e, body1 + 0x10), load_vec(e, body1 + 0x40));
        let linear0 = sub(load_vec(e, body0 + 0x10), load_vec(e, body0 + 0x40));
        let relative = sub(linear0, linear1);
        let first = mul(add_lanes(weighted, mul(relative, row_a)), splat(b));
        let factor = x87_quiet(e.mem.f32(solver_info + 0x40));
        let scale = crate::native::to_float(f64::from(factor) * f64::from(a));
        let second = add_lanes(
            add_lanes(
                mul(load_vec(e, body1 + 0x50), row_c),
                mul(load_vec(e, body0 + 0x50), row_b),
            ),
            mul(
                sub(load_vec(e, body0 + 0x40), load_vec(e, body1 + 0x40)),
                row_a,
            ),
        );
        let sum = sum3(add_lanes(first, mul(second, splat(scale))));
        let right = f64::from(a) * f64::from(x87_quiet(row_a[3])) - f64::from(sum);
        let right = crate::native::to_float(right);
        let record = coefficients + 0xc * index;
        let previous = x87_quiet(e.mem.f32(solutions + 4 * index - 4));
        let coefficient_0 = x87_quiet(e.mem.f32(record));
        let coefficient_1 = x87_quiet(e.mem.f32(record + 4));
        let solution = (f64::from(x87_quiet(right))
            - f64::from(previous) * f64::from(coefficient_0))
            / f64::from(coefficient_1);
        e.mem
            .set_f32(solutions + 4 * index, crate::native::to_float(solution));
    }
    let mut previous_lambda = 0.0f32;
    for index in (0..count).rev() {
        let body0 = e.mem.u32(pairs + 4 * index).wrapping_add(bodies);
        let body1 = e.mem.u32(pairs + 4 * index + 4).wrapping_add(bodies);
        let solution = x87_quiet(e.mem.f32(solutions + 4 * index));
        let coefficient_2 = x87_quiet(e.mem.f32(coefficients + 0xc * index + 8));
        let lambda = crate::native::to_float(
            f64::from(solution) - f64::from(coefficient_2) * f64::from(previous_lambda),
        );
        let impulse0 = mul(load_vec(e, body0 + 0x30), splat(lambda));
        let impulse1 = mul(load_vec(e, body1 + 0x30), splat(lambda));
        let velocity0 = load_vec(e, body0 + 0x10);
        let row_0 = load_vec(e, jacobians + 0x30 * index);
        store_vec(
            e,
            body0 + 0x10,
            add_lanes(mul(splat(impulse0[3]), row_0), velocity0),
        );
        let velocity1 = sub(load_vec(e, body1 + 0x10), mul(splat(impulse1[3]), row_0));
        store_vec(e, body1 + 0x10, velocity1);
        let row_1 = load_vec(e, jacobians + 0x30 * index + 0x10);
        let angular0 = add_lanes(mul(row_1, impulse0), load_vec(e, body0 + 0x20));
        let row_2 = load_vec(e, jacobians + 0x30 * index + 0x20);
        let angular1_old = load_vec(e, body1 + 0x20);
        store_vec(e, body0 + 0x20, angular0);
        store_vec(
            e,
            body1 + 0x20,
            add_lanes(mul(row_2, impulse1), angular1_old),
        );
        let slot = impulses + 4 * index;
        let total = e.mem.f32(slot) + lambda;
        e.mem.set_f32(slot, total);
        previous_lambda = lambda;
    }
}

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn splat(value: f32) -> Vec4 {
    [value; 4]
}

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
