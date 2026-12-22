use crate::havok::contact_storage::terrain_cast_havok::stored;
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
use engine_core::x87::x87_step;
use std::cmp::Ordering;

// Typed from 00e2d6c0
pub fn closest_pair(e: &mut Engine, a: u32, b: u32, out: u32, first: u32, second: u32) {
    let mut best = e.mem.f32(0x0104_da48);
    let eps = e.mem.f32(0x0104_da4c);
    let mut weights = [0.; 2];
    for i in (0..e.mem.i32(a + 16)).rev() {
        let p = a + 0xf70 + i as u32 * 80;
        let x = f64::from(e.mem.f32(p + 64));
        if (x87_step(x) * x).value() > f64::from(best) {
            continue;
        }
        for j in (1..e.mem.i32(b + 16)).rev() {
            let q = b + 0xf70 + j as u32 * 80;
            let y = f64::from(e.mem.f32(q + 64));
            if (x87_step(y) * y).value() > f64::from(best) {
                continue;
            }
            let product = |k: u32| e.mem.f32(p + k) * e.mem.f32(q + k);
            let dot = product(8) + (product(4) + product(0));
            if dot < e.mem.f32(0x0102_295c) {
                continue;
            }
            let cos = f64::from(dot);
            let u = stored((x87_step(x) - x87_step(cos) * y).value());
            let v = stored((x87_step(y) - x87_step(cos) * x).value());
            let (w, score) = if u > eps && v > eps {
                // The larger of the two starts; a tie or a NaN takes the second.
                let second = v.partial_cmp(&u) != Some(Ordering::Less);
                let (near, short, long) = if second { (y, u, v) } else { (x, v, u) };
                let ratio = x87_step(f64::from(short)) / f64::from(long);
                let ratio = f64::from(stored(ratio.value()));
                let den = (x87_step(cos) * ratio + 1.).value();
                let big = stored((x87_step(1.) / den).value());
                let small = stored((x87_step(ratio) * f64::from(big)).value());
                let along = f64::from(stored((x87_step(near) / den).value()));
                let across = f64::from(stored((x87_step(along) * ratio).value()));
                let (w, kept, other) = if second {
                    ([small, big], along, across)
                } else {
                    ([big, small], across, along)
                };
                let sum = f64::from(stored((x87_step(cos) * kept + other).value()));
                let rest = (x87_step(1.) - x87_step(cos) * cos) * kept * kept;
                (w, stored((rest + x87_step(sum) * sum).value()))
            } else if u > eps && y > 0. {
                ([1., 0.], stored((x87_step(x) * x).value()))
            } else if u.partial_cmp(&eps) != Some(Ordering::Greater) && x > f64::from(eps) {
                ([0., 1.], stored((x87_step(y) * y).value()))
            } else {
                ([0.5, 0.5], stored((-x87_step(cos) * cos).value()))
            };
            if score < best {
                best = score;
                weights = w;
                e.mem.set_u32(first, p);
                e.mem.set_u32(second, q);
            }
        }
    }
    let p = e.mem.u32(first);
    let q = e.mem.u32(second);
    let [x, y, z] =
        [0, 4, 8].map(|k| weights[0] * e.mem.f32(p + k) + weights[1] * e.mem.f32(q + k));
    let len = z * z + (y * y + x * x);
    let est = rsqrt_estimate(len);
    let scale = if len == 0. {
        0.
    } else {
        0.5 * est * (3. - len * est * est)
    };
    for (k, v) in [x, y, z].into_iter().enumerate() {
        e.mem.set_f32(
            out + 4 * u32::try_from(k).expect("bounded index"),
            v * scale,
        );
    }
    let dist = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,f64::from(best.max(0.))); registers f64::from(best.max(0.))).f64();
    e.mem.set_f32(out + 12, stored(dist));
}
