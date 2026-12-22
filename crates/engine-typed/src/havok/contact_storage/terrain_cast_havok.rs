use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
use engine_core::x87::x87_step;
fn interpolate(from: f32, to: f32, t: f32) -> f32 {
    use engine_core::x87::{x87_add, x87_mul, x87_sub};
    stored(x87_add(
        f64::from(from),
        x87_mul(x87_sub(f64::from(to), f64::from(from)), f64::from(t)),
    ))
}
pub(in crate::havok) fn stored(x: f64) -> f32 {
    f32::from_bits(engine_core::x87::x87_store32(x))
}

fn mark(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(0x0126_835c);
    let s = e.call(0x00fd_f044, &args![slot]).u32();
    let cursor = e.mem.u32(s + 4);
    if cursor < e.mem.u32(s + 12) {
        let tick = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|t| u32::try_from(t.as_nanos() & u128::from(u32::MAX)).unwrap())
            .unwrap_or_default();
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, tick);
        e.mem.set_u32(s + 4, cursor + 12);
    }
}

fn walk_plane(
    e: &mut Engine,
    shape: u32,
    [x, z]: [i32; 2],
    split: bool,
    upper: bool,
    forward: bool,
) -> (f32, f32, f32) {
    let mut h = |i: i32, j: i32| stored(e.vcall(shape, 52, &[(x + i) as u32, (z + j) as u32]).st0);
    let a = i32::from(!split);
    let (lo, hi) = if forward {
        (h(a, 0), h(1 - a, 1))
    } else {
        let hi = h(1 - a, 1);
        (h(a, 0), hi)
    };
    match (split, upper) {
        (true, true) => {
            let c = h(1, 0);
            (lo, c - lo, hi - c)
        }
        (true, false) => {
            let c = h(0, 1);
            (lo, hi - c, c - lo)
        }
        (false, true) => {
            let c = h(1, 1);
            (lo + hi - c, c - hi, c - lo)
        }
        (false, false) => {
            let c = h(0, 0);
            (c, lo - c, hi - c)
        }
    }
}

// Typed from 00d24b50
pub fn cast(
    e: &mut Engine,
    this: Ptr,
    ray: Ptr,
    extra: u32,
    flag: u8,
    fraction: f32,
    collector: Ptr,
) {
    mark(e, 0x010c_e35c);
    e.with_stack(0x200, |e, block| {
        let f = block.addr() + 64;
        let shape = this.addr();
        let p = ray.addr();
        let hit = f + 192;
        let scale = [0, 4, 8, 12].map(|i| e.mem.f32(shape + 48 + i));
        let start = [0, 1, 2]
            .map(|i| scale[i] * e.mem.f32(p + 4 * u32::try_from(i).expect("bounded index")));
        let delta = [0, 1, 2].map(|i| {
            scale[i]
                * e.mem
                    .f32(p + 16 + 4 * u32::try_from(i).expect("bounded index"))
                - start[i]
        });
        e.vcall(shape, 56, &[f + 19]);
        let mut split = e.mem.u8(f + 19) != 0;
        let width = e.mem.i32(shape + 16) - 1;
        let depth = e.mem.i32(shape + 20) - 1;
        if width <= 0 || depth <= 0 {
            return;
        }
        let sign = if split { -1. } else { 1. };
        let end = [0usize, 1, 2].map(|i| {
            scale[i]
                * e.mem
                    .f32(p + 16 + 4 * u32::try_from(i).expect("vector lane"))
        });
        let direction = [
            delta[0],
            (end[0] + sign * end[2]) - (start[0] + sign * start[2]),
            delta[2],
        ];
        let origin = [start[0], start[0] + sign * start[2], start[2]];
        let step = direction.map(|d| if d > 0. { 1i32 } else { -1 });
        let threshold = e.mem.f32(0x010c_e358);
        let single = direction[1].abs() <= threshold;
        let mut allow = flag != 0;
        let report = |e: &mut Engine, x: i32, z: i32, upper: bool, when: f32, sx: f32, sz: f32| {
            // The walk multiplies each slope difference by the signed axis step.
            // That multiplication also supplies the sign of a flat component.
            let slope = |i: usize, value: f32| {
                let component = if !single && value == 0. {
                    0.0f32.copysign(step[i] as f32)
                } else {
                    -value
                };
                component * scale[i]
            };
            let normal = [
                slope(0, sx),
                scale[1],
                slope(2, sz),
                if single { scale[3] } else { 0. },
            ];
            let [nx, ny, nz, _] = normal;
            let len = nz * nz + (ny * ny + nx * nx);
            let r = rsqrt_estimate(len);
            let inv = if len == 0. {
                0.
            } else {
                0.5 * r * (3. - len * r * r)
            };
            for (i, n) in normal.into_iter().enumerate() {
                e.mem
                    .set_f32(hit + 4 * u32::try_from(i).expect("bounded index"), n * inv);
            }
            e.mem.set_f32(hit + 16, when);
            e.mem.set_u32(
                hit + 20,
                ((u32::try_from(z).expect("nonnegative cell")) << 16)
                    + 2 * u32::try_from(x).expect("nonnegative cell")
                    + u32::from(upper),
            );
            e.mem.set_u32(hit + 32, u32::MAX);
            e.mem.set_u32(hit + 64, 0);
            e.vcall(collector.addr(), 0, &[extra, hit]);
        };
        let cell = |i: u32| {
            let v = e.mem.f32(p + i) + e.mem.f32(shape + 0x40 + i);
            let magic = e.mem.f32(0x011b_1bd0 + i);
            let bits = (v * e.mem.f32(shape + 0x30 + i) + magic).to_bits();
            i32::from_ne_bytes((bits << 10).to_ne_bytes()) >> 16
        };
        if single {
            let (x, z) = (cell(0), cell(8));
            if x < 0 || z < 0 || x >= width || z >= depth {
                return;
            }
            e.vcall(shape, 56, &[f + 31]);
            split = e.mem.u8(f + 31) != 0;
            let (u, v) = (start[0] - x as f32, start[2] - z as f32);
            let upper = if split { u > v } else { u + v > 1. };
            let (h, sx, sz) = walk_plane(e, shape, [x, z], split, upper, true);
            let a = start[1] - (h + u * sx + v * sz);
            let b = a + delta[1] - delta[0] * sx - delta[2] * sz;
            let when = if a >= 0. && b < 0. {
                a / (a - b)
            } else if allow && a < 0. && a - b > fraction {
                0.
            } else {
                return;
            };
            if when < e.mem.f32(collector.addr() + 4) {
                report(e, x, z, upper, when, sx, sz);
            }
            return;
        }

        // Clip the start to the grid. Each triangle ends at an x, z or diagonal
        // plane. Sample the two heights on that edge, then the three corners
        // of a hit triangle only when the collector accepts the crossing.
        let mut entry = 0.0f32;
        let mut entry_axis = None;
        for (i, bound) in [(0, width), (2, depth)] {
            if direction[i].abs() <= threshold {
                if origin[i] < 0. || origin[i] >= bound as f32 {
                    return;
                }
            } else {
                let edge = if step[i] > 0 { 0. } else { bound as f32 };
                let distance = (edge - origin[i]) / direction[i];
                if distance > entry {
                    entry = distance;
                    entry_axis = Some(i);
                }
                if (bound as f32 - edge - origin[i]) / direction[i] < 0. {
                    return;
                }
            }
        }
        if entry > 1. {
            return;
        }
        let mut edge = [0i32; 3];
        let mut next = [f32::INFINITY; 3];
        let mut stride = [f32::INFINITY; 3];
        let mut axis = 0;
        let mut previous = f32::NEG_INFINITY;
        for i in [0, 2, 1] {
            let value = origin[i] + entry * direction[i];
            if !value.is_finite() {
                return;
            }
            let base = if Some(i) == entry_axis {
                if step[i] > 0 {
                    0
                } else {
                    (if i == 0 { width } else { depth }) - 1
                }
            } else if i != 1 && entry == 0. {
                cell(4 * u32::try_from(i).expect("vector lane"))
            } else {
                engine_core::x87::fistp_chop(f64::from(value.floor()))
            };
            edge[i] = base.saturating_add(i32::from(step[i] > 0));
            if direction[i].abs() <= threshold {
                continue;
            }
            if i == 1 && step[i] > 0 && value == value.floor() {
                edge[i] -= 1;
            }
            stride[i] = 1. / direction[i].abs();
            next[i] = stored(engine_core::x87::x87_mul(
                engine_core::x87::x87_sub(f64::from(edge[i]), f64::from(origin[i])),
                (x87_step(f64::from(stride[i])) * f64::from(step[i])).value(),
            ));
            let t = next[i] - stride[i];
            if t > previous {
                previous = t;
                axis = i;
            }
        }
        if let Some(i) = entry_axis {
            axis = i;
            previous = next[i] - stride[i];
        }
        if !(0..=width).contains(&(edge[0] - step[0]))
            || !(0..=depth).contains(&(edge[2] - step[2]))
        {
            return;
        }
        if !previous.is_finite() {
            return;
        }
        edge[axis] = edge[axis].saturating_sub(step[axis]);
        next[axis] = previous;
        let mut last_height = 0.0;
        let mut last: Option<(f32, f32)> = None;

        loop {
            let x = edge[0];
            let z = edge[2];
            if x < 0 || x > width || z < 0 || z > depth {
                break;
            }
            let limit = e.mem.f32(collector.addr() + 4);
            let previous_time = last.map_or(-1., |(time, _)| time);
            if previous_time >= limit {
                break;
            }
            let t = next[axis];
            let point = |i: usize| (1. - t) * start[i] + t * end[i];
            let (px, py, pz) = (point(0), point(1), point(2));
            let (back_x, back_z) = (x - step[0], z - step[2]);
            let same = (step[0] == step[2]) != split;
            let (first, second, weight) = match axis {
                0 => ((x, back_z), (x, z), (pz - z as f32).abs()),
                2 => ((back_x, z), (x, z), (px - x as f32).abs()),
                _ if same => ((back_x, z), (x, back_z), (px - x as f32).abs()),
                _ => ((back_x, back_z), (x, z), (px - x as f32).abs()),
            };
            let mut height = |(u, v): (i32, i32)| {
                stored(
                    e.vcall(
                        shape,
                        52,
                        &[
                            u32::from_ne_bytes(u.to_ne_bytes()),
                            u32::from_ne_bytes(v.to_ne_bytes()),
                        ],
                    )
                    .st0,
                )
            };
            let h0 = height(first);
            let h1 = height(second);
            let surface = interpolate(h1, h0, weight);
            let gap = py - surface;
            if let Some((time, before)) = last {
                let inside = before <= 0. && allow && before - gap > fraction * (t - time);
                let prior = time;
                let (time, before) = if time < 0. && t > 0. {
                    use engine_core::x87::{x87_add, x87_div, x87_mul, x87_sub};
                    let u = f64::from(stored(x87_div(
                        f64::from(t),
                        x87_sub(f64::from(t), f64::from(time)),
                    )));
                    let at_origin = stored(x87_add(
                        x87_mul(x87_sub(1., u), f64::from(surface)),
                        x87_mul(u, f64::from(last_height)),
                    ));
                    (0., start[1] - at_origin)
                } else {
                    (time, before)
                };
                if gap < 0. && (before >= 0. || allow && before - gap > fraction * (t - time)) {
                    let when = if inside {
                        engine_core::typed_call!(
                            crate::dispatch::FAMILY,
                            0x00c9_8210,
                            crate::dispatch::runtime_objects::greater_float(e, 0.0f32, prior)
                        )
                    } else if before < 0. {
                        time.max(0.)
                    } else {
                        use engine_core::x87::{x87_add, x87_div, x87_mul, x87_sub};
                        let ratio = f64::from(stored(x87_div(
                            f64::from(before),
                            x87_sub(f64::from(before), f64::from(gap)),
                        )));
                        stored(x87_add(
                            f64::from(time),
                            x87_mul(x87_sub(f64::from(t), f64::from(time)), ratio),
                        ))
                    };
                    if when >= e.mem.f32(collector.addr() + 4) {
                        break;
                    }
                    if when >= 0. {
                        let cx = x.min(back_x);
                        let cz = z.min(back_z);
                        let mid = (time + t) * 0.5;
                        let u = origin[0] + mid * direction[0] - cx as f32;
                        let v = origin[2] + mid * direction[2] - cz as f32;
                        let upper = if split { u > v } else { u + v > 1. };
                        let (_, sx, sz) = walk_plane(e, shape, [cx, cz], split, upper, step[2] > 0);
                        report(e, cx, cz, upper, when, sx, sz);
                        allow = false;
                    }
                }
            }
            last_height = surface;
            last = Some((t, gap));
            edge[axis] += step[axis];
            next[axis] += stride[axis];
            axis = if next[0] < next[2] { 0 } else { 2 };
            if next[1] < next[axis] {
                axis = 1;
            }
        }
    });
    mark(e, 0x010c_41f8);
}
