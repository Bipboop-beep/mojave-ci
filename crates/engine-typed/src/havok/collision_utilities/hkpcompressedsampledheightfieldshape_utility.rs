use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use engine_core::prelude::*;
use engine_core::x87::{
    rsqrt_estimate, x87_add, x87_load32, x87_load64, x87_m32, x87_mul, x87_store32, x87_sub,
};
const CELL_BIAS: u32 = 0x011b_1bd0;

const HALF: u32 = 0x0101_6248;

const LARGE: u32 = 0x0104_da48;

const ONE: u32 = 0x0101_2068;

const SLOT_DIAGONAL: u32 = 0x38;

const THREE: u32 = 0x0101_7718;

const ZERO: u32 = 0x0101_1d78;

fn cell_plane(
    e: &mut Engine,
    this: u32,
    diagonal: bool,
    (x, z): (u32, u32),
    frac: (f32, f32),
) -> Plane {
    let (fx, fz) = frac;
    let (fx_w, fz_w) = (x87_load32(fx.to_bits()), x87_load32(fz.to_bits()));
    if diagonal {
        let h00 = sample(e, this, x, z);
        let h11 = sample(e, this, x + 1, z + 1);
        let h00_w = x87_load32(h00.to_bits());
        let h11_w = x87_load32(h11.to_bits());
        let (x_slope, z_slope) = if fz_w < fx_w {
            let h10 = sample(e, this, x + 1, z);
            let h10_w = x87_load32(h10.to_bits());
            (
                f32::from_bits(x87_store32(x87_sub(h10_w, h00_w))),
                f32::from_bits(x87_store32(x87_sub(h11_w, h10_w))),
            )
        } else {
            let h01 = sample(e, this, x, z + 1);
            let h01_w = x87_load32(h01.to_bits());
            (
                f32::from_bits(x87_store32(x87_sub(h11_w, h01_w))),
                f32::from_bits(x87_store32(x87_sub(h01_w, h00_w))),
            )
        };
        let across = x87_add(h00_w, x87_mul(x87_load32(z_slope.to_bits()), fz_w));
        let height = f32::from_bits(x87_store32(x87_add(
            across,
            x87_mul(x87_load32(x_slope.to_bits()), fx_w),
        )));
        return Plane {
            x_slope,
            z_slope,
            height,
            anchor: (x, h00),
        };
    }
    let h10 = sample(e, this, x + 1, z);
    let h01 = sample(e, this, x, z + 1);
    let (h10_w, h01_w) = (x87_load32(h10.to_bits()), x87_load32(h01.to_bits()));
    let one = x87_load64(e.mem.f64(ONE_DOUBLE).to_bits());
    if x87_add(fz_w, fx_w) > one {
        let h11 = sample(e, this, x + 1, z + 1);
        let h11_w = x87_load32(h11.to_bits());
        let x_slope = f32::from_bits(x87_store32(x87_sub(h11_w, h01_w)));
        let z_slope = f32::from_bits(x87_store32(x87_sub(h11_w, h10_w)));
        let across = x87_add(h10_w, x87_mul(x87_load32(z_slope.to_bits()), fz_w));
        let height = f32::from_bits(x87_store32(x87_add(
            across,
            x87_mul(x87_sub(fx_w, one), x87_load32(x_slope.to_bits())),
        )));
        Plane {
            x_slope,
            z_slope,
            height,
            anchor: (x + 1, h10),
        }
    } else {
        let h00 = sample(e, this, x, z);
        let h00_w = x87_load32(h00.to_bits());
        let x_slope = f32::from_bits(x87_store32(x87_sub(h10_w, h00_w)));
        let z_slope = f32::from_bits(x87_store32(x87_sub(h01_w, h00_w)));
        let across = x87_add(h00_w, x87_mul(x87_load32(z_slope.to_bits()), fz_w));
        let height = f32::from_bits(x87_store32(x87_add(
            across,
            x87_mul(x87_load32(x_slope.to_bits()), fx_w),
        )));
        Plane {
            x_slope,
            z_slope,
            height,
            anchor: (x + 1, h10),
        }
    }
}

const ONE_DOUBLE: u32 = 0x0101_2070;

struct Plane {
    x_slope: f32,
    z_slope: f32,
    height: f32,

    anchor: (u32, f32),
}

fn sample(e: &mut Engine, this: u32, x: u32, z: u32) -> f32 {
    f32::from_bits(x87_store32(e.vcall(this, SLOT_HEIGHT, &args![x, z]).st0))
}

const SLOT_HEIGHT: u32 = 0x34;

type Vec4 = [f32; 4];

// Typed from 00e49530
pub fn collide_points_outside_the_grid_keep_the_default_vector(
    e: &mut Engine,
    this: Ptr,
    positions: Ptr,
    output: Ptr,
) {
    let this = this.addr();
    let mut cursor = e.mem.u32(positions.addr());
    let count = e.mem.u32(positions.addr() + 4) as i32;
    let mut out = output.addr();
    let default: Vec4 = [
        e.mem.f32(ZERO),
        e.mem.f32(ONE),
        e.mem.f32(ZERO),
        e.mem.f32(LARGE),
    ];
    e.with_stack(0x10, |e, diagonal_byte| {
        for _ in 0..count.max(0) {
            store_vec(e, out, default);
            let scale = load_vec(e, this + 0x30);
            let point = load_vec(e, cursor);
            let scaled = zip_with(point, scale, |p, s| p * s);
            let moved = zip_with(
                zip_with(point, load_vec(e, this + 0x40), |p, o| p + o),
                scale,
                |m, s| m * s,
            );
            let biased = zip_with(moved, load_vec(e, CELL_BIAS), |m, k| m + k);
            let cell_x = (biased[0].to_bits() >> 6) & 0xffff;
            let cell_z = (biased[2].to_bits() >> 6) & 0xffff;
            let in_x = (cell_x as i32) < (e.mem.u32(this + 0x10) as i32).wrapping_sub(1);
            if in_x && (cell_z as i32) < (e.mem.u32(this + 0x14) as i32).wrapping_sub(1) {
                let frac_x = f32::from_bits(x87_store32(x87_sub(
                    x87_load32(scaled[0].to_bits()),
                    f64::from(cell_x as i32),
                )));
                let frac_z = f32::from_bits(x87_store32(x87_sub(
                    x87_load32(scaled[2].to_bits()),
                    f64::from(cell_z as i32),
                )));
                e.vcall(this, SLOT_DIAGONAL, &args![diagonal_byte]);
                let diagonal = e.mem.u8(diagonal_byte.addr()) != 0;
                let plane = cell_plane(e, this, diagonal, (cell_x, cell_z), (frac_x, frac_z));
                e.mem.set_f32(out, -x87_quiet(plane.x_slope));
                e.mem.set_f32(out + 8, -x87_quiet(plane.z_slope));
                let raw = zip_with(load_vec(e, this + 0x30), load_vec(e, out), |s, v| s * v);
                store_vec(e, out, raw);
                let squares = zip_with(raw, raw, |a, b| a * b);
                let sum = sum3(squares);
                let estimate = rsqrt_estimate(sum);
                let factor = if sum == e.mem.f32(ZERO) {
                    0.0
                } else {
                    (e.mem.f32(HALF) * estimate) * (e.mem.f32(THREE) - (sum * estimate) * estimate)
                };
                let unit = raw.map(|lane| factor * lane);
                store_vec(e, out, unit);
                let radius = x87_m32(e.mem.u32(cursor + 0xc));
                let distance_bits = if e.mem.u8(this + 0x1c) == 0 {
                    let height = x87_m32(plane.height.to_bits());
                    let slope = x87_m32(e.mem.u32(this + 0x24));
                    x87_store32(x87_sub(
                        x87_mul(x87_sub(x87_load32(scaled[1].to_bits()), height), slope),
                        radius,
                    ))
                } else {
                    let (anchor_x, anchor_height) = plane.anchor;
                    let anchor: Vec4 = [
                        anchor_x as i32 as f32,
                        anchor_height,
                        cell_z as i32 as f32,
                        e.mem.f32(ZERO),
                    ];
                    let offset = zip_with(scaled, anchor, |q, a| q - a);
                    let weighted = zip_with(offset, load_vec(e, this + 0x20), |o, w| o * w);
                    let along = sum3(zip_with(weighted, unit, |w, n| w * n));
                    x87_store32(x87_sub(x87_load32(along.to_bits()), radius))
                };
                e.mem.set_u32(out + 0xc, distance_bits);
            }
            cursor += 0x10;
            out += 0x10;
        }
    });
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
