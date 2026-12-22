use engine_core::prelude::*;
use engine_core::x87::{fistp, rsqrt_estimate, x87_step, X87Step};

pub(in crate::havok) fn stored(x: f64) -> f32 {
    f32::from_bits(engine_core::x87::x87_store32(x))
}

/// A float as it lies on the x87 stack.
fn wide(value: f32) -> X87Step {
    x87_step(f64::from(value))
}

/// `a - b`, stored as a float.
fn less(a: f32, b: f32) -> f32 {
    (wide(a) - wide(b)).single()
}

/// How far `value` lies from the grid line `cell`.
fn past(value: f32, cell: i32) -> f32 {
    (wide(value) - f64::from(cell)).single()
}

fn mark(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(0x0126_835c);
    let s = e.call(0x00fd_f044, &args![slot]).u32();
    let cursor = e.mem.u32(s + 4);
    if cursor < e.mem.u32(s + 12) {
        let tick = engine_core::time_stamp::time_stamp_low();
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, tick);
        e.mem.set_u32(s + 4, cursor + 12);
    }
}

/// The heightfield: samples at whole x and z, each cell cut into two triangles by a diagonal.
#[derive(Clone, Copy)]
struct Field {
    shape: u32,
    /// The diagonals run along +x +z rather than along +x -z.
    split: bool,
}

impl Field {
    fn height(self, e: &mut Engine, x: i32, z: i32) -> f32 {
        stored(e.vcall(self.shape, 52, &args![x, z]).st0)
    }
}

/// Lanes of the ray's points: the z lane is the third, as in the shape's vectors, and the second holds
/// the coordinate across the diagonals (`x + z` or `x - z`). The height moved to the fourth.
const X: usize = 0;
const DIAGONAL: usize = 1;
const Z: usize = 2;
const Y: usize = 3;

/// The time of a line the ray never reaches.
const NEVER: f32 = 3.402_82e38;

/// The ray against one set of parallel lines a unit apart: the x lines, the diagonals or the z lines.
struct Lines {
    /// How far the ray runs across them.
    length: f32,
    inverse: f32,
    step: i32,
    /// The time from one line to the next, 0 when the ray runs along them.
    stride: f32,
    /// The next line and when the ray crosses it.
    cell: i32,
    next: f32,
}

impl Lines {
    fn new(from: f32, to: f32, cell: i32, flat: f32) -> Lines {
        let along = less(to, from);
        let mut lines = Lines {
            length: along.abs(),
            inverse: 0.,
            step: -1,
            stride: 0.,
            cell,
            next: NEVER,
        };
        if flat > lines.length {
            return lines;
        }
        lines.inverse = (x87_step(1.) / wide(along)).single();
        if along < 0. {
            lines.stride = -lines.inverse;
        } else {
            lines.step = 1;
            lines.stride = lines.inverse;
            lines.cell = cell.wrapping_add(1);
        }
        lines.next = lines.time(from);
        lines
    }

    fn crossed(&self) -> bool {
        self.stride != 0.
    }

    /// When the ray that starts at `from` reaches the line `cell`.
    fn time(&self, from: f32) -> f32 {
        ((x87_step(f64::from(self.cell)) - wide(from)) * wide(self.inverse)).single()
    }

    /// The line before `next`.
    fn previous(&self) -> f32 {
        if self.crossed() {
            less(self.next, self.stride)
        } else {
            -NEVER
        }
    }

    /// Where a ray that starts beside the grid enters it: the first line inside and the time.
    /// `None` when it starts inside, `Some(None)` when it stays outside.
    fn entry(&self, size: i32, from: f32, to: f32) -> Option<Option<(i32, f32)>> {
        let (cell, distance) = if self.step > 0 {
            if self.cell > 0 {
                return None;
            }
            if to < 0. {
                return Some(None);
            }
            (1, -wide(from))
        } else {
            let last = size.wrapping_sub(2);
            if self.cell <= last {
                return None;
            }
            let edge = stored(f64::from(size.wrapping_sub(1)));
            if edge < to {
                return Some(None);
            }
            (last, wide(from) - wide(edge))
        };
        Some(Some((cell, (distance * wide(self.stride)).single())))
    }

    /// The next line of a ray that entered the grid at the time `t`, where it is at `at`. The count of
    /// lines since `cell` is only an estimate: it starts two before and looks for the first line past `at`.
    fn enter(&mut self, cell: i32, t: f32, from: f32, at: f32) {
        let passed = fistp(f64::from((wide(t) * wide(self.length)).single()));
        let mut line = cell
            .wrapping_add(self.step.wrapping_mul(passed))
            .wrapping_sub(2);
        while f64::from(line) <= f64::from(at) {
            line = line.wrapping_add(1);
        }
        self.cell = line.wrapping_add(self.step >> 1);
        if self.crossed() {
            self.next = self.time(from);
        }
    }
}

/// The ray over a line of the field: when, its height and the surface's.
#[derive(Clone, Copy)]
struct Sample {
    time: f32,
    height: f32,
    surface: f32,
}

/// When the ray goes through the surface between two lines, if it does. `depth` is set when a ray that
/// starts under the surface hits it too, once it goes down against it by more than that per time.
fn crossing(
    e: &mut Engine,
    before: Sample,
    now: Sample,
    start_height: f32,
    depth: Option<f32>,
) -> Option<f32> {
    if now.surface <= now.height {
        return None;
    }
    let under = less(now.height, now.surface);
    if let Some(depth) = depth {
        let over = less(before.height, before.surface);
        let span = less(now.time, before.time);
        if f64::from(under) >= (wide(over) - wide(span) * wide(depth)).value() {
            return None;
        }
        if over <= 0. {
            return Some(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00c9_8210,
                crate::dispatch::runtime_objects::greater_float(e, 0.0f32, before.time)
            ));
        }
    } else if before.surface > before.height {
        return None;
    }
    if before.time >= 0. {
        let over = less(before.height, before.surface);
        let share = (wide(over) / (wide(over) - wide(under))).single();
        let span = wide(now.time) - wide(before.time);
        return Some((wide(share) * span + wide(before.time)).single());
    }
    // The line before is behind the ray's start: the surface under the start lies between the two.
    let share = (wide(now.time) / (wide(now.time) - wide(before.time))).single();
    let surface = (x87_step(1.) - wide(share)) * wide(now.surface);
    let surface = (surface + wide(share) * wide(before.surface)).single();
    let mut over = less(start_height, surface);
    if over < 0. {
        depth?;
        over = 0.;
    }
    let share = (wide(over) / (wide(over) - wide(under))).single();
    Some((wide(share) * wide(now.time)).single())
}

/// Tells the collector of a hit: its normal, time and triangle.
struct Report {
    hit: u32,
    shape: u32,
    extra: u32,
    collector: u32,
}

impl Report {
    fn send(&self, e: &mut Engine, normal: [f32; 4], time: f32, [x, z]: [i32; 2], upper: bool) {
        let lanes = [0u32, 4, 8, 12];
        let scale = lanes.map(|lane| e.mem.f32(self.shape + 0x30 + lane));
        let [nx, ny, nz, nw] = std::array::from_fn(|i| normal[i] * scale[i]);
        let square = nz * nz + (ny * ny + nx * nx);
        let estimate = rsqrt_estimate(square);
        let inverse = if square == 0. {
            0.
        } else {
            0.5 * estimate * (3. - square * estimate * estimate)
        };
        for (lane, n) in lanes.into_iter().zip([nx, ny, nz, nw]) {
            e.mem.set_f32(self.hit + lane, n * inverse);
        }
        let cell = z.wrapping_shl(15).wrapping_add(x).wrapping_mul(2);
        e.mem.set_f32(self.hit + 0x10, time);
        e.mem
            .set_i32(self.hit + 0x14, cell.wrapping_add(i32::from(upper)));
        e.mem.set_u32(self.hit + 0x20, u32::MAX);
        e.mem.set_u32(self.hit + 0x40, 0);
        e.vcall(self.collector, 0, &[self.extra, self.hit]);
    }

    /// The largest time the collector still takes.
    fn limit(&self, e: &Engine) -> f32 {
        e.mem.f32(self.collector + 4)
    }
}

/// A ray that crosses at most one set of lines, which in practice is a vertical one: only the triangle
/// under its start counts.
fn cast_down(
    e: &mut Engine,
    field: Field,
    [x, z]: [i32; 2],
    start: [f32; 4],
    end: [f32; 4],
    depth: Option<f32>,
    report: &Report,
) {
    let (u, v) = (past(start[X], x), past(start[Z], z));
    let (surface, slope_x, slope_z, upper);
    if field.split {
        let origin = field.height(e, x, z);
        let opposite = field.height(e, x + 1, z + 1);
        upper = v < u;
        if upper {
            let corner = field.height(e, x + 1, z);
            (slope_x, slope_z) = (less(corner, origin), less(opposite, corner));
        } else {
            let corner = field.height(e, x, z + 1);
            (slope_x, slope_z) = (less(opposite, corner), less(corner, origin));
        }
        surface = wide(slope_z) * wide(v) + wide(origin) + wide(slope_x) * wide(u);
    } else {
        let along_x = field.height(e, x + 1, z);
        let along_z = field.height(e, x, z + 1);
        upper = (wide(u) + wide(v)).value() > 1.;
        if upper {
            let corner = field.height(e, x + 1, z + 1);
            (slope_x, slope_z) = (less(corner, along_z), less(corner, along_x));
            surface =
                wide(slope_z) * wide(v) + wide(along_x) + (wide(u) - x87_step(1.)) * wide(slope_x);
        } else {
            let corner = field.height(e, x, z);
            (slope_x, slope_z) = (less(along_x, corner), less(along_z, corner));
            surface = wide(slope_z) * wide(v) + wide(corner) + wide(slope_x) * wide(u);
        }
    }
    let surface = surface.single();
    let (over, under) = (less(start[Y], surface), less(end[Y], surface));
    if over < under {
        return;
    }
    let time = match depth {
        Some(depth) if over < 0. => {
            if f64::from(under) > (wide(over) - wide(depth)).value() {
                return;
            }
            0.
        }
        None if over < 0. => return,
        _ if under >= 0. => return,
        _ => (wide(over) / (wide(over) - wide(under))).single(),
    };
    if report.limit(e) > time {
        report.send(e, [-slope_x, 1., -slope_z, 1.], time, [x, z], upper);
    }
}

/// Follows the ray from line to line. Between two lines it is over one triangle.
fn walk(
    e: &mut Engine,
    field: Field,
    mut lines: [Lines; 3],
    start: [f32; 4],
    end: [f32; 4],
    mut depth: Option<f32>,
    report: &Report,
) {
    let size = [16, 20].map(|at| e.mem.i32(field.shape + at));
    let point =
        |t: f32| -> [f32; 4] { std::array::from_fn(|lane| (1. - t) * start[lane] + end[lane] * t) };
    let mut at = start;
    let cell = lines[X].cell;
    for (axis, other, size, count_from) in [(X, Z, size[0], lines[Z].cell), (Z, X, size[1], cell)] {
        match lines[axis].entry(size, start[axis], end[axis]) {
            None => {}
            Some(None) => return,
            Some(Some((cell, t))) => {
                at = point(t);
                lines[axis].cell = cell;
                lines[axis].next = (wide(lines[axis].stride) + wide(t)).single();
                lines[other].enter(count_from, t, start[other], at[other]);
            }
        }
    }
    let outside = |cell: i32, size: i32| cell as u32 >= size as u32;
    let [step_x, step_z] = [lines[X].step, lines[Z].step];
    if outside(lines[X].cell, size[0]) || outside(lines[X].cell.wrapping_sub(step_x), size[0]) {
        return;
    }

    // Whether the ray crosses the diagonal of a cell between two of its sides, rather than run beside it
    // from one side to the next. The diagonals it meets are then every second line.
    let across = lines[DIAGONAL].crossed() && (step_x == step_z) != field.split;
    let step = lines[DIAGONAL].step;
    let mut diagonal = if field.split {
        lines[X].cell.wrapping_sub(lines[Z].cell)
    } else {
        lines[X].cell.wrapping_add(lines[Z].cell)
    };
    let beside = past(at[DIAGONAL], diagonal);
    let mut diagonal_next;
    if across {
        diagonal_next = beside.abs() <= 1. || beside.is_nan();
        if !diagonal_next {
            diagonal = diagonal.wrapping_sub(step);
        }
    } else {
        diagonal_next = step as f32 * beside > 0.;
        if diagonal_next {
            diagonal = diagonal.wrapping_add(step);
        }
    }
    lines[DIAGONAL].cell = diagonal;
    lines[DIAGONAL].next = if lines[DIAGONAL].crossed() {
        let time = (x87_step(f64::from(diagonal)) - wide(start[DIAGONAL]))
            * wide(lines[DIAGONAL].stride)
            * f64::from(step);
        time.single()
    } else {
        NEVER
    };

    // The two sets of lines the next one can belong to.
    let steep = lines[Z].length > lines[X].length;
    let candidates = |diagonal_next: bool| match (across, steep, diagonal_next) {
        (true, _, true) => (DIAGONAL, DIAGONAL),
        (true, _, false) => (X, Z),
        (false, true, true) => (X, DIAGONAL),
        (false, true, false) => (Z, Z),
        (false, false, true) => (DIAGONAL, Z),
        (false, false, false) => (X, X),
    };
    // Begin at the last line before the start.
    let previous = [X, DIAGONAL, Z].map(|axis| lines[axis].previous());
    let (first, second) = candidates(diagonal_next);
    let mut axis = if previous[second] < previous[first] {
        first
    } else {
        second
    };
    lines[axis].next = less(lines[axis].next, lines[axis].stride);
    lines[axis].cell = lines[axis].cell.wrapping_sub(lines[axis].step);

    let mut before = Sample {
        time: -1.,
        height: 0.,
        surface: NEVER,
    };
    loop {
        let (x, z) = (lines[X].cell, lines[Z].cell);
        if outside(x, size[0]) || outside(z, size[1]) || report.limit(e) < before.time {
            return;
        }
        let (back_x, back_z) = (x.wrapping_sub(step_x), z.wrapping_sub(step_z));
        let time = lines[axis].next;
        let at = point(time);
        // The surface between the two samples at the ends of the line.
        let (from, to, along) = match axis {
            X => ([x, back_z], [x, z], past(at[Z], z)),
            Z => ([back_x, z], [x, z], past(at[X], x)),
            _ if across => ([back_x, z], [x, back_z], past(at[X], x)),
            _ => ([back_x, back_z], [x, z], past(at[X], x)),
        };
        let from = field.height(e, from[0], from[1]);
        let to = field.height(e, to[0], to[1]);
        let surface = (wide(from) - wide(to)) * wide(along.abs()) + wide(to);
        let now = Sample {
            time,
            height: at[Y],
            surface: surface.single(),
        };
        let hit = crossing(e, before, now, start[Y], depth);
        before = now;
        if let Some(time) = hit {
            if report.limit(e) < time {
                return;
            }
            // The triangle between the two lines: which corner is the third one.
            let third_x;
            let (slope_x, slope_z);
            if across {
                let a = field.height(e, x, back_z);
                let b = field.height(e, back_x, z);
                third_x = axis == DIAGONAL;
                if third_x {
                    let corner = field.height(e, back_x, back_z);
                    (slope_x, slope_z) = (less(corner, a), less(corner, b));
                } else {
                    let corner = field.height(e, x, z);
                    (slope_x, slope_z) = (less(b, corner), less(a, corner));
                }
            } else {
                let b = field.height(e, back_x, back_z);
                let a = field.height(e, x, z);
                third_x = axis == X || axis == DIAGONAL && steep;
                if third_x {
                    let corner = field.height(e, x, back_z);
                    (slope_x, slope_z) = (less(b, corner), less(corner, a));
                } else {
                    let corner = field.height(e, back_x, z);
                    (slope_x, slope_z) = (less(corner, a), less(b, corner));
                }
            }
            let ahead = if third_x { back_z > z } else { z > back_z };
            let normal = [step_x as f32 * slope_x, 1., step_z as f32 * slope_z, 0.];
            let cell = [x.min(back_x), z.min(back_z)];
            report.send(e, normal, time, cell, ahead != field.split);
            depth = None;
        }
        lines[axis].cell = lines[axis].cell.wrapping_add(lines[axis].step);
        lines[axis].next = (wide(lines[axis].stride) + wide(lines[axis].next)).single();
        diagonal_next = !diagonal_next;
        let (first, second) = candidates(diagonal_next);
        axis = if lines[first].next < lines[second].next {
            first
        } else {
            second
        };
    }
}

// Typed from 00d24b50
/// Casts a ray against a sampled heightfield and tells `collector` of the triangles it goes through from
/// above. With `flag`, a ray that starts under the surface hits it as well, once it is `fraction` deeper.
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
        let frame = block.addr() + 64;
        let (shape, ray) = (this.addr(), ray.addr());
        let lane = |e: &Engine, at: u32| [0u32, 4, 8, 12].map(|lane| e.mem.f32(at + lane));
        let scale = lane(e, shape + 0x30);
        let bias = lane(e, shape + 0x40);
        let magic = lane(e, 0x011b_1bd0);
        let from = lane(e, ray);
        // The cell comes out of the float's own bits: added to 3 * 65536, its last six bits are fractions.
        // It rounds, so a start a hair before the next line already counts to the cell behind it.
        let cell = |lane: usize| {
            let sum = (bias[lane] + from[lane]) * scale[lane] + magic[lane];
            (sum.to_bits() as i32) << 10 >> 16
        };
        let cells = [cell(X), cell(Z)];
        e.vcall(shape, 56, &[frame + 0x13]);
        let split = e.mem.u8(frame + 0x13) != 0;
        let ends = [from, lane(e, ray + 0x10)].map(|end| {
            let [x, y, z, _] = std::array::from_fn(|lane| end[lane] * scale[lane]);
            let across = if split {
                wide(x) - wide(z)
            } else {
                wide(z) + wide(x)
            };
            [x, across.single(), z, y]
        });
        let [start, end] = ends;
        let flat = e.mem.f32(0x010c_e358);
        let lines = [
            Lines::new(start[X], end[X], cells[0], flat),
            Lines::new(start[DIAGONAL], end[DIAGONAL], 0, flat),
            Lines::new(start[Z], end[Z], cells[1], flat),
        ];
        let depth = (flag != 0).then_some(fraction);
        let report = Report {
            hit: frame + 0xc0,
            shape,
            extra,
            collector: collector.addr(),
        };
        if lines.iter().filter(|lines| !lines.crossed()).count() < 2 {
            let field = Field { shape, split };
            walk(e, field, lines, start, end, depth, &report);
            return;
        }
        let cells = [lines[X].cell, lines[Z].cell];
        let inside =
            |index: i32, at: u32| (index as u32) < e.mem.i32(shape + at).wrapping_sub(1) as u32;
        if inside(cells[0], 16) && inside(cells[1], 20) {
            e.vcall(shape, 56, &[frame + 0x1f]);
            let split = e.mem.u8(frame + 0x1f) != 0;
            let field = Field { shape, split };
            cast_down(e, field, cells, start, end, depth, &report);
        }
    });
    mark(e, 0x010c_41f8);
}
