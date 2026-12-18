use crate::havok::maths;
use crate::havok::maths::Vec4;
use crate::havok::solver::angular;
use crate::havok::solver::angular_friction;
use crate::havok::solver::angular_friction_2d;
use crate::havok::solver::angular_limits;
use crate::havok::solver::angular_motor;
use crate::havok::solver::angular_to_linear;
use crate::havok::solver::chain;
use crate::havok::solver::contact_pair;
use crate::havok::solver::friction;
use crate::havok::solver::friction_2d;
use crate::havok::solver::friction_3d;
use crate::havok::solver::limited;
use crate::havok::solver::motor;
use crate::havok::solver::one_dimensional;
use crate::havok::solver::one_sided;
use crate::havok::solver::position_corrected;
use crate::havok::solver::select;
use crate::havok::solver::split_linear;
use crate::havok::solver::table;
use crate::havok::solver::two_limits;
use crate::havok::solver::two_sided;
use crate::havok::solver::velocity_change;
use crate::native::Real;
use engine_core::prelude::*;

const LICENSE_FLAG: u32 = 0x0126_9204;

const STIFF_SPRING_CHAIN: u32 = 0x00d8_93a0;

const BALL_AND_SOCKET_CHAIN: u32 = 0x00d8_9690;

const POWERED_CHAIN: u32 = 0x00d8_a3a0;

const INVERSE: u32 = 0x30;

fn ld(e: &Engine, at: u32) -> Vec4 {
    maths::load(e, at)
}

fn st(e: &mut Engine, at: u32, v: Vec4) {
    maths::store(e, at, v);
}

use crate::havok::solver::Solve;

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
            gravity: [0.0; 4],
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
