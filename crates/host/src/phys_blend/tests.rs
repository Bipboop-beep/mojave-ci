//! Tests for `phys_blend`.

use super::*;

/// A step of 1/64 s, so the test times add up exactly.
const STEP: f32 = 0.015_625;

fn sample(time: f32, x: f32) -> Sample {
    Sample {
        time,
        centre: [x, 0.0, 0.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        inverse_from_previous: 1.0 / STEP,
    }
}

/// A sweep from `t0` to `t0 + 16 ms`, moving along x from `x0` to `x1`.
fn step_sweep(t0: f32, x0: f32, x1: f32) -> Sweep {
    Sweep {
        start: Sample {
            inverse_from_previous: 0.0,
            ..sample(t0, x0)
        },
        end: sample(t0 + STEP, x1),
        centre_local: [0.0; 3],
    }
}

/// The step as the world's last one.
fn take(body: &mut Body, sweep: Sweep) -> bool {
    take_step(body, &sweep, (sweep.start.time, sweep.end.time))
}

/// Where T - 16 ms falls for frames of any length: by the accumulator's rule the simulated
/// time P after a frame is within a step either side of T, so T - 16 ms lies inside the last
/// two steps, and the table brackets it.
#[test]
fn the_drawing_time_lies_inside_the_last_two_steps() {
    let mut body = Body::default();
    let mut x = 0.0;
    for n in 0..4 {
        let t0 = n as f32 * STEP;
        assert!(take(&mut body, step_sweep(t0, x, x + 1.0)));
        x += 1.0;
    }
    assert_eq!(body.samples.len(), 5);
    let p = body.samples[4].time;
    for lead in [-1.0f32, -0.5, -0.06, 0.0, 0.25, 0.5, 0.99] {
        let t = p + lead * STEP;
        let at = t - STEP;
        match drawn_at(&body.samples, at, [0.0; 3]) {
            Drawn::Between(_, position) => {
                // Linear in time: x = at / step, the path's own place.
                let expected = at / STEP;
                assert!(
                    (position[0] - expected).abs() < 1e-3,
                    "{lead}: {position:?}"
                );
            }
            other => panic!("{lead} steps ahead: {other:?}"),
        }
    }
    // At or after the last step's end: drawn as the original draws it.
    assert_eq!(drawn_at(&body.samples, p, [0.0; 3]), Drawn::AsIs);
}

/// The blend between a step's ends is `approxTransformAt`'s: centre and rotation linear,
/// rotation normalised, position = centre - rotated local centre.
#[test]
fn the_blend_is_havoks_swept_transform() {
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let start = Sample {
        time: 1.0,
        centre: [0.0, 0.0, 0.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        inverse_from_previous: 0.0,
    };
    let end = Sample {
        time: 1.0 + STEP,
        centre: [2.0, 0.0, 0.0],
        rotation: [0.0, 0.0, half, half],
        inverse_from_previous: 1.0 / STEP,
    };
    let Drawn::Between(q, p) = drawn_at(&[start, end], 1.0 + STEP / 2.0, [1.0, 0.0, 0.0]) else {
        panic!()
    };
    // Halfway: a rotation of 45 degrees about z (normalised lerp of 0 and 90).
    let angle = 2.0 * q[2].atan2(q[3]);
    assert!((angle - std::f32::consts::FRAC_PI_4).abs() < 1e-5, "{q:?}");
    let rotated = apply(&rotation_matrix(q), [1.0, 0.0, 0.0]);
    assert!((p[0] - (1.0 - rotated[0])).abs() < 1e-6);
    assert!((p[1] + rotated[1]).abs() < 1e-6);
}

/// A body that just woke (no table) is drawn from its first step's start, never before it.
#[test]
fn a_body_that_just_woke_starts_at_its_first_step() {
    let mut body = Body::default();
    assert!(take(&mut body, step_sweep(5.0, 10.0, 11.0)));
    assert_eq!(body.samples.len(), 2);
    let Drawn::First(_, p) = drawn_at(&body.samples, 5.0 - 0.004, [0.0; 3]) else {
        panic!()
    };
    assert_eq!(p[0], 10.0);
    // A sleeping body (its sweep isn't the world's last step) has no table.
    assert!(!take_step(
        &mut body,
        &step_sweep(5.0, 11.0, 11.0),
        (5.0 + STEP, 5.0 + 2.0 * STEP)
    ));
    assert!(body.samples.is_empty());
}

/// A teleport or `SetPosition`: the step's start isn't the end kept, or the kept end
/// changed without a step. The table starts again from the new place.
#[test]
fn a_teleport_starts_the_table_again() {
    let mut body = Body::default();
    take(&mut body, step_sweep(0.0, 0.0, 1.0));
    take(&mut body, step_sweep(STEP, 1.0, 2.0));
    assert_eq!(body.samples.len(), 3);
    // The next step starts at 500, not 2.
    take(&mut body, step_sweep(2.0 * STEP, 500.0, 501.0));
    assert_eq!(
        body.samples.iter().map(|s| s.centre[0]).collect::<Vec<_>>(),
        [500.0, 501.0]
    );
    // The same step seen again but its end moved (`SetPosition` between frames).
    take(&mut body, step_sweep(2.0 * STEP, 900.0, 900.0));
    assert_eq!(
        body.samples.iter().map(|s| s.centre[0]).collect::<Vec<_>>(),
        [900.0, 900.0]
    );
    // Nothing drawn before the restart, even with T - 16 ms earlier.
    let Drawn::First(_, p) = drawn_at(&body.samples, 0.0, [0.0; 3]) else {
        panic!()
    };
    assert_eq!(p[0], 900.0);
    // Time going back (a new world) starts again too.
    take(&mut body, step_sweep(0.5, 3.0, 4.0));
    assert_eq!(body.samples[0].time, 0.5);
    assert_eq!(body.samples.len(), 2);
}

/// A frame with two steps: the start of the last joins the table, the step before is
/// bridged by the two ends seen.
#[test]
fn steps_not_seen_are_bridged() {
    let mut body = Body::default();
    take(&mut body, step_sweep(0.0, 0.0, 1.0));
    take(&mut body, step_sweep(2.0 * STEP, 2.0, 3.0));
    assert_eq!(
        body.samples.iter().map(|s| s.centre[0]).collect::<Vec<_>>(),
        [0.0, 1.0, 2.0, 3.0]
    );
    let Drawn::Between(_, p) = drawn_at(&body.samples, 1.5 * STEP, [0.0; 3]) else {
        panic!()
    };
    assert!((p[0] - 1.5).abs() < 1e-4, "{p:?}");
    // A teleport in a frame with two steps: no slide across it, the table starts again.
    take(&mut body, step_sweep(5.0 * STEP, 500.0, 501.0));
    assert_eq!(
        body.samples.iter().map(|s| s.centre[0]).collect::<Vec<_>>(),
        [500.0, 501.0]
    );
    // So does a turn the body can't make in that time.
    let mut turned = step_sweep(7.0 * STEP, 502.0, 503.0);
    turned.start.rotation = [0.0, 0.0, 1.0, 0.0];
    turned.end.rotation = [0.0, 0.0, 1.0, 0.0];
    take(&mut body, turned);
    assert_eq!(body.samples.len(), 2);
    assert_eq!(body.samples[0].time, 7.0 * STEP);
}

/// A body that hit something: Havok stepped it back to the time of impact, so its sweep
/// ends half way through the world's step; it is held there to the step's end, and the next
/// step goes on from it.
#[test]
fn a_step_cut_short_by_an_impact_holds_to_the_steps_end() {
    let mut body = Body::default();
    take(&mut body, step_sweep(0.0, 0.0, 1.0));
    let mut impact = step_sweep(STEP, 1.0, 1.5);
    impact.end.time = 1.5 * STEP;
    impact.end.inverse_from_previous = 2.0 / STEP;
    assert!(take_step(&mut body, &impact, (STEP, 2.0 * STEP)));
    let times: Vec<f32> = body.samples.iter().map(|s| s.time / STEP).collect();
    let xs: Vec<f32> = body.samples.iter().map(|s| s.centre[0]).collect();
    assert_eq!(times, [0.0, 1.0, 1.5, 2.0]);
    assert_eq!(xs, [0.0, 1.0, 1.5, 1.5]);
    assert!(take(&mut body, step_sweep(2.0 * STEP, 1.5, 1.0)));
    assert_eq!(body.samples.last().unwrap().centre[0], 1.0);
    assert_eq!(body.samples.len(), 5);
    let Drawn::Between(_, p) = drawn_at(&body.samples, 1.25 * STEP, [0.0; 3]) else {
        panic!()
    };
    assert!((p[0] - 1.25).abs() < 1e-4, "{p:?}");
    // A sweep that ends after the world's step isn't this step's.
    let mut late = step_sweep(3.0 * STEP, 1.0, 1.0);
    late.end.time = 5.0 * STEP;
    assert!(!take_step(&mut body, &late, (3.0 * STEP, 4.0 * STEP)));
}

// ---- The scene: nodes, collision objects and Havok bodies in guest memory. --------------

const IS_NODE: u32 = 0x7000_0010;
const NOT_NODE: u32 = 0x7000_0020;

struct Scene {
    e: Box<Engine>,
    world: u32,
    simulation: u32,
    node_vtable: u32,
    leaf_vtable: u32,
}

/// The state goes with the engine, so a later test's engine at the same address starts clean.
impl Drop for Scene {
    fn drop(&mut self) {
        states().remove(&key(&self.e));
    }
}

impl Scene {
    fn new() -> Scene {
        let mut e = Box::new(Engine::new());
        for (address, value) in [
            (CARRIED_TIME, 0.0f32),
            (MAX_TIME, STEP),
            (TIME_MULTIPLIER, 1.0),
            (HAVOK_TO_GAME, 7.0),
        ] {
            e.map(address, 4);
            e.mem.set_f32(address, value);
        }
        // The transform product `00a68bf0` calls (`this * other` into `out`), as plain math:
        // the test is of the blend, not of the product's x87 order.
        e.register(0x0062_c250, |e, a| {
            let (this, out, other) = (a[0], a[1], a[2]);
            let ta: [f32; 13] = floats(e, this);
            let tb: [f32; 13] = floats(e, other);
            let ra: [f32; 9] = std::array::from_fn(|i| ta[i]);
            let rb: [f32; 9] = std::array::from_fn(|i| tb[i]);
            let rotation = multiply(&ra, &rb);
            let turned = apply(&ra, [tb[9], tb[10], tb[11]]);
            for (i, value) in rotation.iter().enumerate() {
                e.mem.set_f32(out + 4 * i as u32, *value);
            }
            for (k, value) in turned.iter().enumerate() {
                e.mem
                    .set_f32(out + 36 + 4 * k as u32, ta[9 + k] + ta[12] * value);
            }
            e.mem.set_f32(out + 48, ta[12] * tb[12]);
            out.into_ret()
        });
        e.register(IS_NODE, |_, a| a[0].into_ret());
        e.register(NOT_NODE, |_, _| 0u32.into_ret());
        let node_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(node_vtable + AS_NODE_SLOT, IS_NODE);
        e.mem
            .set_u32(node_vtable + UPDATE_WORLD_DATA_SLOT, AV_UPDATE_WORLD_DATA);
        let leaf_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(leaf_vtable + AS_NODE_SLOT, NOT_NODE);
        e.mem
            .set_u32(leaf_vtable + UPDATE_WORLD_DATA_SLOT, AV_UPDATE_WORLD_DATA);
        // A run's state left at this address by an engine of an earlier test is not this one's.
        states().remove(&key(&e));
        let world = e.mem.alloc(0x200);
        let simulation = e.mem.alloc(0x40);
        e.mem.set_u32(world + WORLD_SIMULATION, simulation);
        install(&mut e);
        Scene {
            e,
            world,
            simulation,
            node_vtable,
            leaf_vtable,
        }
    }

    /// A node (an `NiNode` with room for 4 children, or a leaf) with a bound, under `parent`.
    fn node(&mut self, parent: u32, is_node: bool, offset_x: f32) -> u32 {
        let e = &mut self.e;
        let node = e.mem.alloc(0xb0);
        e.mem.set_u32(
            node,
            if is_node {
                self.node_vtable
            } else {
                self.leaf_vtable
            },
        );
        e.mem.set_u32(node + 0x18, parent);
        let bound = e.mem.alloc(0x10);
        e.mem.set_f32(bound + 0xc, 3.0);
        e.mem.set_u32(node + NODE_BOUND, bound);
        // Local and world: identity rotation, scale 1.
        for base in [0x34, NODE_WORLD] {
            for i in [0, 4, 8] {
                e.mem.set_f32(node + base + 4 * i, 1.0);
            }
            e.mem.set_f32(node + base + 0x30, 1.0);
        }
        e.mem.set_f32(node + 0x34 + 0x24, offset_x);
        if is_node {
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(node + NODE_CHILDREN, block);
        }
        if parent != 0 {
            let count = u32::from(e.mem.u16(parent + NODE_CHILD_COUNT));
            let block = e.mem.u32(parent + NODE_CHILDREN);
            e.mem.set_u32(block + 4 * count, node);
            e.mem.set_u16(parent + NODE_CHILD_COUNT, count as u16 + 1);
            e.call(NODE_WORLD_UPDATE, &args![node]);
        }
        node
    }

    /// A free body on `node`, its collision object noted as `hktoNiTransform` leaves it,
    /// at centre x `x` (Havok units).
    fn body(&mut self, node: u32, x: f32) -> (u32, u32) {
        let e = &mut self.e;
        let havok = e.mem.alloc(0x200);
        e.mem.set_u32(havok + HAVOK_WORLD, self.world);
        e.mem.set_f32(havok + SWEEP_ROTATION_START + 12, 1.0);
        e.mem.set_f32(havok + SWEEP_ROTATION_END + 12, 1.0);
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body + BODY_HAVOK, havok);
        let collision = e.mem.alloc(0x14);
        e.mem.set_u32(collision + COLLISION_NODE, node);
        e.mem.set_u32(collision + COLLISION_BODY, body);
        e.mem.set_u32(node + NODE_COLLISION, collision);
        self.place(havok, x, x);
        (collision, havok)
    }

    /// The body stepped from `x0` to `x1` in the world's step that ends at `end`, the
    /// node set to the end as `hktoNiTransform` does and noted.
    fn step(&mut self, collision: u32, havok: u32, end: f32, x0: f32, x1: f32) {
        let e = &mut self.e;
        e.mem.set_f32(self.world + WORLD_STEP_END, end);
        e.mem.set_f32(self.simulation + SIMULATION_TIME, end);
        self.place(havok, x0, x1);
        let e = &mut self.e;
        e.mem.set_f32(havok + SWEEP_CENTRE_START + 12, end - STEP);
        e.mem.set_f32(havok + SWEEP_CENTRE_END + 12, 1.0 / STEP);
        let node = e.mem.u32(collision + COLLISION_NODE);
        e.mem.set_f32(node + NODE_WORLD + 0x24, 7.0 * x1);
        note(e, collision);
    }

    fn place(&mut self, havok: u32, x0: f32, x1: f32) {
        let e = &mut self.e;
        e.mem.set_f32(havok + SWEEP_CENTRE_START, x0);
        e.mem.set_f32(havok + SWEEP_CENTRE_END, x1);
        e.mem.set_f32(havok + HAVOK_TRANSLATION, x1);
    }
}

fn world_of(e: &Engine, node: u32) -> [u32; 13] {
    words(e, node + NODE_WORLD)
}

/// The nodes are drawn blended, the node below the body moves with it, and after the drawing
/// every world transform and bound is bit for bit what it was.
#[test]
fn the_drawing_sees_the_blend_and_every_node_is_put_back() {
    let mut s = Scene::new();
    let root = s.node(0, true, 0.0);
    let item = s.node(root, true, 0.0);
    let mesh = s.node(item, false, 2.0);
    let (collision, havok) = s.body(item, 0.0);
    s.step(collision, havok, 1.0, 0.0, 1.0);
    s.step(collision, havok, 1.0 + STEP, 1.0, 2.0);
    // Simulated time at the end of the second step, a quarter step carried: T - one step is
    // a quarter step after the first step's end, x = 1.25 Havok units.
    s.e.mem.set_f32(CARRIED_TIME, 0.25 * STEP);
    // The scene graph's update: the mesh follows the item, its bound centred on it.
    s.e.call(NODE_WORLD_UPDATE, &args![mesh]);
    let nodes = [root, item, mesh];
    let bounds: Vec<u32> = nodes.iter().map(|n| s.e.mem.u32(n + NODE_BOUND)).collect();
    let mesh_world_x = s.e.mem.f32(mesh + NODE_WORLD + 0x24);
    assert_eq!(mesh_world_x, 16.0);
    s.e.mem.set_f32(bounds[2], mesh_world_x);
    let before: Vec<[u32; 13]> = nodes.iter().map(|n| world_of(&s.e, *n)).collect();
    let bounds_before: Vec<[u32; 4]> = bounds.iter().map(|b| words(&s.e, *b)).collect();
    let written = blend_for_drawing(&mut s.e);
    let x = s.e.mem.f32(item + NODE_WORLD + 0x24);
    assert!((x - 7.0 * 1.25).abs() < 1e-4, "{x}");
    let mesh_x = s.e.mem.f32(mesh + NODE_WORLD + 0x24);
    assert!((mesh_x - (x + 2.0)).abs() < 1e-4, "{mesh_x}");
    let bound_x = s.e.mem.f32(bounds[2]);
    assert!((bound_x - mesh_x).abs() < 1e-4, "{bound_x}");
    assert_eq!(world_of(&s.e, root), before[0]);
    put_back(&mut s.e, &written);
    for (i, n) in nodes.iter().enumerate() {
        assert_eq!(world_of(&s.e, *n), before[i], "node {i}");
        assert_eq!(words::<4>(&s.e, bounds[i]), bounds_before[i], "bound {i}");
    }
}

/// A node with its own world update below a body (a world-space particle system, a
/// fixed-rotation `BSValueNode`) is left as the original sets it, and a keyframed body isn't
/// blended at all.
#[test]
fn own_world_updates_and_keyframed_bodies_are_left_alone() {
    let mut s = Scene::new();
    let root = s.node(0, true, 0.0);
    let item = s.node(root, true, 0.0);
    let particles = s.node(item, false, 2.0);
    let own = s.e.mem.alloc(0x100);
    s.e.mem.set_u32(own + AS_NODE_SLOT, NOT_NODE);
    // `NiParticleSystem::UpdateWorldData`.
    s.e.mem.set_u32(own + UPDATE_WORLD_DATA_SLOT, 0x00c1_add0);
    s.e.mem.set_u32(particles, own);
    let (collision, havok) = s.body(item, 0.0);
    s.step(collision, havok, 1.0, 0.0, 1.0);
    s.step(collision, havok, 1.0 + STEP, 1.0, 2.0);
    let before = world_of(&s.e, particles);
    let written = blend_for_drawing(&mut s.e);
    assert_eq!(written.len(), 1);
    assert_eq!(world_of(&s.e, particles), before);
    put_back(&mut s.e, &written);
    // Keyframed: no note, nothing written.
    let other = s.node(root, false, 0.0);
    let (collision, havok) = s.body(other, 0.0);
    s.e.mem.set_u8(havok + MOTION_TYPE, 4);
    s.step(collision, havok, 1.0 + 2.0 * STEP, 2.0, 3.0);
    assert!(blend_for_drawing(&mut s.e).iter().all(|w| w.node != other));
}

/// A noted object freed and its memory used again (another vtable) isn't written.
#[test]
fn a_note_whose_object_changed_is_dropped() {
    let mut s = Scene::new();
    let root = s.node(0, true, 0.0);
    let item = s.node(root, false, 0.0);
    let (collision, havok) = s.body(item, 0.0);
    s.step(collision, havok, 1.0, 0.0, 1.0);
    s.step(collision, havok, 1.0 + STEP, 1.0, 2.0);
    s.e.mem.set_u32(collision, 0x0102_0304);
    assert!(blend_for_drawing(&mut s.e).is_empty());
}

/// A note counts only for the drawing right after it: a body `hktoNiTransform` didn't reach
/// in this frame (its object may be gone, its memory used again by the same class) isn't
/// written.
#[test]
fn a_note_from_an_earlier_frame_writes_nothing() {
    let mut s = Scene::new();
    let root = s.node(0, true, 0.0);
    let item = s.node(root, false, 0.0);
    let (collision, havok) = s.body(item, 0.0);
    s.step(collision, havok, 1.0, 0.0, 1.0);
    s.step(collision, havok, 1.0 + STEP, 1.0, 2.0);
    let written = blend_for_drawing(&mut s.e);
    assert_eq!(written.len(), 1);
    put_back(&mut s.e, &written);
    assert!(blend_for_drawing(&mut s.e).is_empty());
}

/// The nodes go back when the game's world update on a node below the body unwinds, and
/// when the drawing does.
#[test]
fn an_unwind_while_writing_or_drawing_puts_everything_back() {
    let mut s = Scene::new();
    let root = s.node(0, true, 0.0);
    let item = s.node(root, true, 0.0);
    let mesh = s.node(item, false, 2.0);
    let (collision, havok) = s.body(item, 0.0);
    let nodes = [root, item, mesh];
    let both = |s: &mut Scene| {
        s.step(collision, havok, 1.0, 0.0, 1.0);
        s.step(collision, havok, 1.0 + STEP, 1.0, 2.0);
        s.e.call(NODE_WORLD_UPDATE, &args![mesh]);
    };
    both(&mut s);
    let before: Vec<[u32; 13]> = nodes.iter().map(|n| world_of(&s.e, *n)).collect();
    // The drawing unwinds.
    let drew = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        draw_blended(&mut s.e, |e| {
            assert_ne!(world_of(e, item), before[1]);
            panic!("the drawing stops");
        })
    }));
    assert!(drew.is_err());
    for (i, n) in nodes.iter().enumerate() {
        assert_eq!(world_of(&s.e, *n), before[i], "node {i} after the drawing");
    }
    // The world update on the mesh writes half its transform, then unwinds.
    both(&mut s);
    s.e.register(NODE_WORLD_UPDATE, |e, a| {
        e.mem.set_f32(a[0] + NODE_WORLD + 0x24, 1234.0);
        panic!("the world update stops");
    });
    let wrote = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        draw_blended(&mut s.e, |_| unreachable!())
    }));
    assert!(wrote.is_err());
    for (i, n) in nodes.iter().enumerate() {
        assert_eq!(world_of(&s.e, *n), before[i], "node {i} after the writing");
    }
}

/// A node something else wrote during the drawing keeps that write.
#[test]
fn a_write_during_the_drawing_stays() {
    let mut s = Scene::new();
    let root = s.node(0, true, 0.0);
    let item = s.node(root, false, 0.0);
    let (collision, havok) = s.body(item, 0.0);
    s.step(collision, havok, 1.0, 0.0, 1.0);
    s.step(collision, havok, 1.0 + STEP, 1.0, 2.0);
    let written = blend_for_drawing(&mut s.e);
    assert_eq!(written.len(), 1);
    s.e.mem.set_f32(item + NODE_WORLD + 0x24, 99.0);
    put_back(&mut s.e, &written);
    assert_eq!(s.e.mem.f32(item + NODE_WORLD + 0x24), 99.0);
}

/// A node that changed after `hktoNiTransform` (game logic moved it) isn't blended, and a
/// body that didn't run the world's last step (asleep) is drawn as it is.
#[test]
fn moved_or_sleeping_bodies_are_drawn_as_they_are() {
    let mut s = Scene::new();
    let root = s.node(0, true, 0.0);
    let item = s.node(root, false, 0.0);
    let (collision, havok) = s.body(item, 0.0);
    s.step(collision, havok, 1.0, 0.0, 1.0);
    s.step(collision, havok, 1.0 + STEP, 1.0, 2.0);
    s.e.mem.set_f32(item + NODE_WORLD + 0x28, 5.0);
    assert!(blend_for_drawing(&mut s.e).is_empty());
    let other = s.node(root, false, 0.0);
    let (collision, havok) = s.body(other, 0.0);
    s.step(collision, havok, 1.0, 0.0, 1.0);
    s.e.mem.set_f32(s.world + WORLD_STEP_END, 2.0);
    assert!(blend_for_drawing(&mut s.e).is_empty());
}

/// The vanilla preset registers neither address: the translations run as they are.
#[test]
fn vanilla_registers_nothing() {
    use crate::fixes::Choice;
    let vanilla = Choice::vanilla();
    assert!(!vanilla.is_on(&FIX));
    let fixes = Choice::from_parts(None, |_| None).unwrap();
    assert!(fixes.is_on(&FIX));
    let off = Choice::from_parts(None, |name| {
        (name == "NV_PRESET" || name == "NV_PHYS_BLEND")
            .then(|| if name == "NV_PRESET" { "fixes" } else { "0" }.to_string())
    })
    .unwrap();
    assert!(!off.is_on(&FIX));
    // Installed vanilla: `hktoNiTransform` notes nothing, there is no state for the engine.
    let mut e = Box::new(Engine::new());
    // Whatever an earlier test's engine at this address left.
    states().remove(&key(&e));
    crate::fixes::install(&mut e, &vanilla);
    assert!(!states().contains_key(&key(&e)));
    assert!(blend_for_drawing(&mut e).is_empty());
}
