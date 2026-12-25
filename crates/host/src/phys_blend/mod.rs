//! Smooth drawing of physics bodies at high frame rates (`NV_PHYS_BLEND`), a fix of the `fixes`
//! preset ([`crate::fixes`], docs/FIXES.md): **not 1:1 with FalloutNV.exe**, and in the `vanilla`
//! preset nothing here runs.
//!
//! **What the original draws.** Havok steps the world 16 ms at a time whatever the frame rate
//! (`bhkWorld::Update` `00c6ae70`, after the accumulator `00c66760`). Once a frame the scene
//! graph's update hands every free body's node the body's state as it is then
//! (`bhkCollisionObject::hktoNiTransform` `00c65a80`; ragdoll bones reach it through
//! `bhkBlendCollisionObject`), and the frame is drawn from the nodes. That update comes before
//! the frame's world step, so the node holds the end of the step before the last: measured, 11 ms
//! behind the game's clock on average, between 0 and 23 (144 frames a second). Nothing blends
//! it: on a
//! frame with no step a dropped item, a ragdoll or debris is drawn where it was, on a frame with
//! one it jumps 16 ms of motion. At 144 frames a second 56% of the frames show a moving body
//! frozen, at 60 one frame in 24 moves it double (measure/hf-motion, 2026-11-06). Havok keeps,
//! per body, the step's swept transform and has the formula to draw between its ends
//! (`hkSweptTransform::approxTransformAt` `00cf22d0`); in this exe only the visual debugger
//! calls it.
//!
//! **What this does.** The simulation is not touched: same 16 ms steps, same nodes for every
//! piece of game logic. Only around the frame's drawing (`008706b0`, which picks the frame's
//! draw routine and runs culling, shadows and the passes) each moving body's node gets the body
//! as it was at the game's time minus one step (T - 16 ms, with T the world's current time plus
//! the accumulator's carried remainder `012677b0`): always between two steps Havok has run, so
//! it is interpolation, never extrapolation. The blend is `approxTransformAt`'s: the centre of
//! mass moved linearly, the rotation quaternion moved linearly and normalised, the position
//! rebuilt from the centre of mass. The nodes below the body's node (those without a collision
//! object of their own) are refreshed with the game's own world update (`00a68bf0`) and their
//! bounds moved with them; after the drawing every world transform and bound written is put back
//! as it was, unless something else wrote it in between (then that write stays). Bodies are drawn
//! one step (16 ms) behind the game's clock, about 5 ms later on average than the original's.
//!
//! **Which bodies.** The ones `hktoNiTransform` set in this frame (`00c65a80` is registered as
//! itself plus a note of the node, the body and the state it gave the node), whose node still holds that
//! transform at the drawing and whose body ran the world's last step (a sleeping body is drawn
//! as it is). Per body a small table keeps the last steps' ends (time, centre, rotation); a step
//! Havok cut short at a time of impact ends there and holds to the step's end, as the body does
//! in the simulation. It starts again (the body drawn from its last step's start, never before it) when
//! a body has just woken, when the last step's start isn't the end kept (a teleport, a
//! `SetPosition`, a new cell or world), or when the kept end changed without a step.
//!
//! What it doesn't do: the bounds of the nodes above a body (a cell's merged bound) keep the
//! original's, at most one step of motion apart; a node below a body with a collision object
//! that isn't blended (a keyframed attachment), or whose class has its own world update (a
//! world-space particle system, a fixed-rotation `BSValueNode`), stays where the original puts
//! it with everything below it; keyframed bodies (motion type 4) are drawn as the original does.

use crate::fixes::Fix;
use engine::prelude::*;
use engine::units::bshavok::bhkcollisionobject::bhk_collision_object_hk_to_ni_transform;
use engine::units::fallout_misc::main_p2::fn_008706b0;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::sync::Mutex;

/// `bhkCollisionObject::hktoNiTransform`: the free body's state to its node.
pub const HK_TO_NI_TRANSFORM: u32 = 0x00c6_5a80;
/// The frame's drawing: picks the draw routine (`00870a00`, `00870bd0` or `008707c0`).
pub const DRAW_FRAME: u32 = 0x0087_06b0;

/// The row in [`crate::fixes::FIXES`].
pub const FIX: Fix = Fix {
    name: "smooth physics drawing",
    env: "NV_PHYS_BLEND",
    addresses: &[HK_TO_NI_TRANSFORM, DRAW_FRAME],
    summary: "free bodies drawn between Havok's 16 ms steps, one step behind the clock",
    install,
};

/// The collision object: its node (`m_pkSceneObject`) and its body (`spWorldObject`).
const COLLISION_NODE: u32 = 0x08;
const COLLISION_BODY: u32 = 0x10;
/// The `bhkRigidBody`'s Havok body (`hkpRigidBody`).
const BODY_HAVOK: u32 = 0x08;
/// The `hkpRigidBody`: its world, its transform's translation, and its swept transform
/// (`hkpMotion` at `+0xe0`, the sweep at the motion's `+0x50`: `00c86490`): the centre of mass
/// at the step's start (`w`: the start time) and end (`w`: one over the step), the rotation at
/// the start and end, and the centre of mass in the body's own space.
const HAVOK_WORLD: u32 = 0x08;
const MOTION_TYPE: u32 = 0xe8;
const HAVOK_TRANSLATION: u32 = 0x120;
const SWEEP_CENTRE_START: u32 = 0x130;
const SWEEP_CENTRE_END: u32 = 0x140;
const SWEEP_ROTATION_START: u32 = 0x150;
const SWEEP_ROTATION_END: u32 = 0x160;
const SWEEP_CENTRE_LOCAL: u32 = 0x170;
/// The `hkpWorld`: its simulation, and the last step's end time (`hkpSimulation::integrate`
/// `00cf9340` writes the step's start and end at `+0x1d0`; the start also moves to the times of
/// impact the continuous simulation works through, so only the end is read, and the step taken
/// is the world update's own: `fMaxTime` times the time multiplier).
const WORLD_SIMULATION: u32 = 0x08;
const WORLD_STEP_END: u32 = 0x1d4;
/// The `hkpSimulation`'s current time (`hkpWorld::getCurrentTime` `00c91020`): the frame's
/// marker once the world's update has run.
const SIMULATION_TIME: u32 = 0x14;
/// The accumulator's carried remainder, `fMaxTime` and the global time multiplier: the step the
/// world update takes is their product (`00c6af33`).
const CARRIED_TIME: u32 = 0x0126_77b0;
const MAX_TIME: u32 = 0x0126_7b38;
const TIME_MULTIPLIER: u32 = 0x011a_c3a0;
/// Game units per Havok unit (`004587d0`, what `bhkRigidBody::GetPosition` multiplies by).
const HAVOK_TO_GAME: u32 = 0x011c_3d18;
/// `NiAVObject`: the parent, the collision object, the world bound (a 16-byte block: centre and
/// radius) and the world transform (rotation, translation, scale: 13 words).
const NODE_COLLISION: u32 = 0x1c;
const NODE_BOUND: u32 = 0x20;
const NODE_WORLD: u32 = 0x68;
/// `NiNode`'s children (`NiTArray`: the element block and the count) and the virtual slot that
/// answers the object for an `NiNode` and 0 otherwise.
const NODE_CHILDREN: u32 = 0xa0;
const NODE_CHILD_COUNT: u32 = 0xa6;
const AS_NODE_SLOT: u32 = 0x0c;
/// The object's own world update without a collision object (`00a68bf0`): the parent's world
/// transform times its local one.
const NODE_WORLD_UPDATE: u32 = 0x00a6_8bf0;
/// `NiAVObject::UpdateWorldData` (`00a68c60`: the collision object's, else `00a68bf0`) and its
/// vtable slot; a class with another there does more than the parent's transform times its own.
const AV_UPDATE_WORLD_DATA: u32 = 0x00a6_8c60;
const UPDATE_WORLD_DATA_SLOT: u32 = 0xb8;

/// Whether the object's world update is `NiAVObject`'s own.
fn plain_world_update(e: &Engine, object: u32) -> bool {
    let vtable = e.mem.u32(object);
    vtable != 0 && e.mem.u32(vtable + UPDATE_WORLD_DATA_SLOT) == AV_UPDATE_WORLD_DATA
}
/// Kept samples per body: enough to reach two steps back (where T - 16 ms always is) when each
/// step ended early and holds.
const KEPT_SAMPLES: usize = 6;
/// Drawings after which a body nothing refreshed is forgotten.
const FORGET_AFTER: u64 = 600;

/// Registers the note at `00c65a80` and the blended drawing at `008706b0`.
pub fn install(e: &mut Engine) {
    let log = std::env::var_os("NV_PHYS_BLEND_LOG").and_then(|path| {
        std::fs::File::create(path)
            .ok()
            .map(std::io::BufWriter::new)
    });
    states().insert(
        key(e),
        State {
            log,
            ..State::default()
        },
    );
    e.register(HK_TO_NI_TRANSFORM, hk_to_ni_entry);
    e.register(DRAW_FRAME, draw_frame_entry);
}

fn hk_to_ni_entry(e: &mut Engine, a: &[u32]) -> Ret {
    bhk_collision_object_hk_to_ni_transform(e, Ptr::new(a[0]));
    note(e, a[0]);
    Ret::default()
}

fn draw_frame_entry(e: &mut Engine, a: &[u32]) -> Ret {
    draw_blended(e, |e| {
        fn_008706b0(e, Ptr::new(a[0]), a[1], a[2] as u8, a[3] as u8)
    });
    Ret::default()
}

/// Plans the blend (reads only), then writes it and draws under one guard: whatever was written
/// goes back after the drawing, and also when the writing or the drawing unwinds (a stop, or a
/// C++ exception the game catches further out), which then goes on unwinding.
fn draw_blended(e: &mut Engine, draw: impl FnOnce(&mut Engine)) {
    let moves = plan_blend(e);
    let mut written = Vec::new();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        write_moves(e, &moves, &mut written);
        draw(e);
    }));
    put_back(e, &written);
    if let Err(unwinding) = result {
        std::panic::resume_unwind(unwinding);
    }
}

/// What `hktoNiTransform` gave a node.
#[derive(Clone, Debug)]
struct Note {
    node: u32,
    body: u32,
    havok: u32,
    /// The vtables of the collision object, the node and the body: a cheap check against memory
    /// used again by another class (not against the same class: a note counts only in the frame
    /// it was taken, [`plan_blend`]).
    vtables: [u32; 3],
    /// The node's world rotation and translation after it (12 words).
    world: [u32; 12],
    /// The Havok body's state it came from: rotation (x, y, z, w) and translation.
    rotation: [f32; 4],
    translation: [f32; 3],
    /// The drawing count when it was taken.
    taken: u64,
}

/// One step end of a body: Havok time, centre of mass, rotation, and one over the time since the
/// sample before it (the step's own `1 / dt` when the two are a step's ends).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sample {
    time: f32,
    centre: [f32; 3],
    rotation: [f32; 4],
    inverse_from_previous: f32,
}

#[derive(Default, Debug)]
struct Body {
    samples: Vec<Sample>,
    used: u64,
}

#[derive(Default)]
struct State {
    notes: HashMap<u32, Note>,
    bodies: HashMap<u32, Body>,
    drawings: u64,
    log: Option<std::io::BufWriter<std::fs::File>>,
}

/// The run's state, by run ([`key`]; tests have one each).
fn states() -> std::sync::MutexGuard<'static, HashMap<usize, State>> {
    static STATES: std::sync::OnceLock<Mutex<HashMap<usize, State>>> = std::sync::OnceLock::new();
    STATES
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The run's kernel table's address (`Engine::kernel`), which every game thread's engine context
/// shares with real threads (ADR-0015); the engine's own address is the main thread's only, so a
/// note made on another thread was dropped.
fn key(e: &Engine) -> usize {
    e.kernel.id()
}

fn words<const N: usize>(e: &Engine, at: u32) -> [u32; N] {
    std::array::from_fn(|i| e.mem.u32(at + 4 * i as u32))
}

fn floats<const N: usize>(e: &Engine, at: u32) -> [f32; N] {
    std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32))
}

fn set_words(e: &mut Engine, at: u32, values: &[u32]) {
    for (i, value) in values.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *value);
    }
}

fn vtables_of(e: &Engine, collision: u32, node: u32, body: u32) -> [u32; 3] {
    [collision, node, body].map(|object| e.mem.u32(object))
}

/// After `hktoNiTransform`: notes the node, the body and the state the node was given.
fn note(e: &mut Engine, collision: u32) {
    let node = e.mem.u32(collision + COLLISION_NODE);
    let body = e.mem.u32(collision + COLLISION_BODY);
    if node == 0 || body == 0 {
        return;
    }
    let havok = e.mem.u32(body + BODY_HAVOK);
    // `hktoNiTransform` itself gives the node nothing from a body of motion type 5 in a world;
    // a keyframed body (motion type 4: animation drives it, a ragdoll at full animation blend)
    // is left as the original draws it.
    let motion_type = if havok != 0 {
        e.mem.u8(havok + MOTION_TYPE)
    } else {
        0
    };
    if havok == 0 || motion_type == 4 || (motion_type == 5 && e.mem.u32(havok + HAVOK_WORLD) != 0) {
        return;
    }
    let note = Note {
        node,
        body,
        havok,
        vtables: vtables_of(e, collision, node, body),
        world: words(e, node + NODE_WORLD),
        rotation: floats(e, havok + SWEEP_ROTATION_END),
        translation: floats(e, havok + HAVOK_TRANSLATION),
        taken: 0,
    };
    let mut states = states();
    if let Some(state) = states.get_mut(&key(e)) {
        let taken = state.drawings;
        state.notes.insert(collision, Note { taken, ..note });
    }
}

/// The last step as the body holds it.
#[derive(Clone, Copy, Debug)]
struct Sweep {
    start: Sample,
    end: Sample,
    centre_local: [f32; 3],
}

/// The sweep as the body holds it: the end's time is the start's plus one over `inverse` (the
/// `w` of the end centre).
fn sweep(e: &Engine, havok: u32) -> Sweep {
    let start: [f32; 4] = floats(e, havok + SWEEP_CENTRE_START);
    let end: [f32; 4] = floats(e, havok + SWEEP_CENTRE_END);
    Sweep {
        start: Sample {
            time: start[3],
            centre: [start[0], start[1], start[2]],
            rotation: floats(e, havok + SWEEP_ROTATION_START),
            inverse_from_previous: 0.0,
        },
        end: Sample {
            time: start[3] + 1.0 / end[3],
            centre: [end[0], end[1], end[2]],
            rotation: floats(e, havok + SWEEP_ROTATION_END),
            inverse_from_previous: end[3],
        },
        centre_local: floats(e, havok + SWEEP_CENTRE_LOCAL),
    }
}

fn same_state(a: &Sample, b: &Sample) -> bool {
    a.centre.map(f32::to_bits) == b.centre.map(f32::to_bits)
        && a.rotation.map(f32::to_bits) == b.rotation.map(f32::to_bits)
}

/// The samples the world's last step (start and end time) gives a body: its sweep's start and
/// end, and, when the sweep ends before the step does, the end held to the step's end (Havok
/// steps a body that hit something back to the time of impact, and it stays there for the rest
/// of the step). `None` when the sweep isn't inside the step: the body didn't run it (asleep).
fn step_samples(sweep: &Sweep, world_step: (f32, f32)) -> Option<Vec<Sample>> {
    let (step_start, step_end) = world_step;
    let step = step_end - step_start;
    let margin = 0.01 * step;
    let inverse = sweep.end.inverse_from_previous;
    let ran = step > 0.0
        && inverse > 0.0
        && inverse.is_finite()
        && sweep.start.time >= step_start - margin
        && sweep.end.time > sweep.start.time
        && sweep.end.time <= step_end + margin;
    if !ran {
        return None;
    }
    let mut samples = vec![sweep.start];
    if sweep.end.time >= step_end - margin {
        // The step's own end time, so the next step's start matches it exactly.
        samples.push(Sample {
            time: step_end,
            ..sweep.end
        });
    } else {
        samples.push(sweep.end);
        samples.push(Sample {
            time: step_end,
            inverse_from_previous: 1.0 / (step_end - sweep.end.time),
            ..sweep.end
        });
    }
    Some(samples)
}

/// Distance (centre of mass, Havok units) and turn (radians) between two samples.
fn change(a: &Sample, b: &Sample) -> (f32, f32) {
    let distance = (0..3)
        .map(|k| (b.centre[k] - a.centre[k]).powi(2))
        .sum::<f32>()
        .sqrt();
    let dot: f32 = (0..4).map(|k| a.rotation[k] * b.rotation[k]).sum();
    (distance, 2.0 * dot.abs().min(1.0).acos())
}

/// Whether the steps not seen between the last sample kept and the new step's start can be the
/// body's own motion: the distance and the turn across them are at most twice what the body's
/// fastest neighbouring step would cover in that time, plus a little (0.05 Havok units, 0.1
/// radians).
fn bridge_is_motion(kept: &[Sample], last: &Sample, start: &Sample, new: &[Sample]) -> bool {
    let rate = |a: &Sample, b: &Sample| {
        let (distance, turn) = change(a, b);
        let time = (b.time - a.time).max(f32::MIN_POSITIVE);
        (distance / time, turn / time)
    };
    let mut rates = vec![rate(&new[0], &new[1])];
    if let [.., before, _] = kept {
        rates.push(rate(before, last));
    }
    let speed = rates.iter().map(|r| r.0).fold(0.0, f32::max);
    let spin = rates.iter().map(|r| r.1).fold(0.0, f32::max);
    let gap = start.time - last.time;
    let (distance, turn) = change(last, start);
    distance <= 2.0 * speed * gap + 0.05 && turn <= 2.0 * spin * gap + 0.1
}

/// Takes the body's last step into its table (`step_samples`). Answers whether the body ran the
/// world's last step; a body that didn't has no table.
fn take_step(body: &mut Body, sweep: &Sweep, world_step: (f32, f32)) -> bool {
    let Some(new) = step_samples(sweep, world_step) else {
        body.samples.clear();
        return false;
    };
    let step = world_step.1 - world_step.0;
    let (start, newest) = (new[0], new[new.len() - 1]);
    let restart = match body.samples.last().copied() {
        None => true,
        // The same step as before: unchanged, or moved by something else (`SetPosition`).
        Some(last) if last.time == newest.time => !same_state(&last, &newest),
        // The step after the last one kept: it starts where that one ended, or the body was
        // put somewhere else.
        Some(last) if last.time == start.time => {
            if same_state(&last, &start) {
                body.samples.extend_from_slice(&new[1..]);
                false
            } else {
                true
            }
        }
        // Steps not seen in between (a frame with two or three): their start joins the table,
        // unless the body got there faster than it moves on either side (a teleport or a
        // `SetPosition` in that frame), which starts again.
        Some(last)
            if last.time < start.time
                && start.time - last.time <= 3.5 * step
                && bridge_is_motion(&body.samples, &last, &start, &new) =>
        {
            let gap = start.time - last.time;
            body.samples.push(Sample {
                inverse_from_previous: 1.0 / gap,
                ..start
            });
            body.samples.extend_from_slice(&new[1..]);
            false
        }
        // Time went back or jumped (a new world, a long pause): start again.
        Some(_) => true,
    };
    if restart {
        body.samples = new;
    }
    let excess = body.samples.len().saturating_sub(KEPT_SAMPLES);
    body.samples.drain(..excess);
    true
}

/// How a body is drawn at the time `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drawn {
    /// Between two kept step ends: the blended rotation and position (Havok units).
    Between([f32; 4], [f32; 3]),
    /// Before the first kept: that one.
    First([f32; 4], [f32; 3]),
    /// At or after the last: as the original draws it.
    AsIs,
}

/// The body at the time `at`, from its table (`approxTransformAt`'s formula between two samples).
fn drawn_at(samples: &[Sample], at: f32, centre_local: [f32; 3]) -> Drawn {
    let Some(last) = samples.last() else {
        return Drawn::AsIs;
    };
    if at >= last.time {
        return Drawn::AsIs;
    }
    let first = samples[0];
    if at < first.time {
        let (rotation, position) = place(first.centre, first.rotation, centre_local);
        return Drawn::First(rotation, position);
    }
    let i = samples
        .windows(2)
        .position(|pair| pair[0].time <= at && at < pair[1].time)
        .unwrap_or(samples.len() - 2);
    let (a, b) = (samples[i], samples[i + 1]);
    let t = (at - a.time) * b.inverse_from_previous;
    let centre: [f32; 3] = std::array::from_fn(|k| (1.0 - t) * a.centre[k] + b.centre[k] * t);
    // Consecutive Havok rotations stay on one side; a pair across steps not seen is checked.
    let dot: f32 = (0..4).map(|k| a.rotation[k] * b.rotation[k]).sum();
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    let rotation: [f32; 4] =
        std::array::from_fn(|k| (1.0 - t) * a.rotation[k] + sign * b.rotation[k] * t);
    let (rotation, position) = place(centre, normalised(rotation), centre_local);
    Drawn::Between(rotation, position)
}

fn normalised(q: [f32; 4]) -> [f32; 4] {
    let length_squared: f32 = q.iter().map(|v| v * v).sum();
    if length_squared == 0.0 {
        return q;
    }
    let inverse = 1.0 / length_squared.sqrt();
    q.map(|v| v * inverse)
}

/// The body's position from its centre of mass: centre minus the rotated local centre.
fn place(centre: [f32; 3], rotation: [f32; 4], centre_local: [f32; 3]) -> ([f32; 4], [f32; 3]) {
    let r = rotation_matrix(rotation);
    let rotated = apply(&r, centre_local);
    (rotation, std::array::from_fn(|k| centre[k] - rotated[k]))
}

/// The rotation matrix (row-major, as `NiMatrix3` holds it) of a Havok quaternion (x, y, z, w).
fn rotation_matrix(q: [f32; 4]) -> [f32; 9] {
    let [x, y, z, w] = q;
    [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y - w * z),
        2.0 * (x * z + w * y),
        2.0 * (x * y + w * z),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z - w * x),
        2.0 * (x * z - w * y),
        2.0 * (y * z + w * x),
        1.0 - 2.0 * (x * x + y * y),
    ]
}

fn apply(m: &[f32; 9], v: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|r| m[3 * r] * v[0] + m[3 * r + 1] * v[1] + m[3 * r + 2] * v[2])
}

fn multiply(a: &[f32; 9], b: &[f32; 9]) -> [f32; 9] {
    std::array::from_fn(|i| {
        let (r, c) = (i / 3, i % 3);
        (0..3).map(|k| a[3 * r + k] * b[3 * k + c]).sum()
    })
}

fn transposed(m: &[f32; 9]) -> [f32; 9] {
    std::array::from_fn(|i| m[3 * (i % 3) + i / 3])
}

/// The node's world rotation and translation for the body drawn at `rotation`, `position` (Havok
/// units), from what the note says the node holds for the body's noted state: the same rigid
/// move, so a node set through a local offset (`bhkRigidBodyT`) moves with its body.
fn moved_world(note: &Note, rotation: [f32; 4], position: [f32; 3], scale: f32) -> [u32; 12] {
    let world: [f32; 12] = note.world.map(f32::from_bits);
    let node_rotation: [f32; 9] = std::array::from_fn(|i| world[i]);
    let node_translation = [world[9], world[10], world[11]];
    let relative = multiply(
        &rotation_matrix(rotation),
        &transposed(&rotation_matrix(note.rotation)),
    );
    let new_rotation = multiply(&relative, &node_rotation);
    let offset: [f32; 3] =
        std::array::from_fn(|k| node_translation[k] - scale * note.translation[k]);
    let turned = apply(&relative, offset);
    let new_translation: [f32; 3] = std::array::from_fn(|k| turned[k] + scale * position[k]);
    let mut out = [0u32; 12];
    for i in 0..9 {
        out[i] = new_rotation[i].to_bits();
    }
    for k in 0..3 {
        out[9 + k] = new_translation[k].to_bits();
    }
    out
}

/// A node written for the drawing: its world transform and bound before and after. `world_after`
/// is `None` while the game's world update runs on the node (if that unwinds, the node is put
/// back whatever it holds).
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    node: u32,
    world_before: [u32; 13],
    world_after: Option<[u32; 13]>,
    bound: u32,
    bound_before: [u32; 4],
    bound_after: [u32; 4],
}

/// [`plan_blend`] and [`write_moves`] without the guard (tests).
pub fn blend_for_drawing(e: &mut Engine) -> Vec<Written> {
    let moves = plan_blend(e);
    let mut written = Vec::new();
    write_moves(e, &moves, &mut written);
    written
}

/// Each moving body's node and the world rotation and translation to draw it with; reads only.
/// A note counts only for the drawing right after it: `hktoNiTransform` ran on that collision
/// object in this frame's scene update, so it was a live object of the scene in this frame. (An
/// older note could name memory freed and used again by an object of the same class, which the
/// pointer and vtable checks below can't tell.)
fn plan_blend(e: &mut Engine) -> Vec<(u32, [u32; 12])> {
    let mut states = states();
    let Some(state) = states.get_mut(&key(e)) else {
        return Vec::new();
    };
    state.drawings += 1;
    let drawings = state.drawings;
    let carried = e.mem.f32(CARRIED_TIME);
    let step = e.mem.f32(MAX_TIME) * e.mem.f32(TIME_MULTIPLIER);
    let scale = e.mem.f32(HAVOK_TO_GAME);
    let mut collisions: Vec<u32> = state.notes.keys().copied().collect();
    collisions.sort_unstable();
    let mut moves: Vec<(u32, [u32; 12])> = Vec::new();
    let mut lines = Vec::new();
    for collision in collisions {
        let note = state.notes[&collision].clone();
        let valid = e.mem.u32(collision + COLLISION_NODE) == note.node
            && e.mem.u32(collision + COLLISION_BODY) == note.body
            && e.mem.u32(note.body + BODY_HAVOK) == note.havok
            && vtables_of(e, collision, note.node, note.body) == note.vtables
            && words::<12>(e, note.node + NODE_WORLD) == note.world;
        if !valid || note.taken + 1 != drawings {
            state.notes.remove(&collision);
            continue;
        }
        let world = e.mem.u32(note.havok + HAVOK_WORLD);
        let simulation = if world != 0 {
            e.mem.u32(world + WORLD_SIMULATION)
        } else {
            0
        };
        if simulation == 0 {
            continue;
        }
        let now = e.mem.f32(simulation + SIMULATION_TIME);
        let at = ((f64::from(now) + f64::from(carried)) - f64::from(step)) as f32;
        let step_end = e.mem.f32(world + WORLD_STEP_END);
        let step_start = step_end - step;
        let sweep = sweep(e, note.havok);
        let body = state.bodies.entry(note.havok).or_default();
        body.used = drawings;
        let ran = take_step(body, &sweep, (step_start, step_end));
        let drawn = if ran {
            drawn_at(&body.samples, at, sweep.centre_local)
        } else {
            Drawn::AsIs
        };
        let (kind, after) = match drawn {
            Drawn::Between(rotation, position) => {
                ('b', Some(moved_world(&note, rotation, position, scale)))
            }
            Drawn::First(rotation, position) => {
                ('f', Some(moved_world(&note, rotation, position, scale)))
            }
            Drawn::AsIs => (if ran { 'n' } else { 's' }, None),
        };
        if state.log.is_some() {
            let shown = after.unwrap_or(note.world);
            lines.push(format!(
                "B\t{collision:08x}\t{kind}\t{at:.6}\t{step_end:.6}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}",
                f32::from_bits(note.world[9]),
                f32::from_bits(note.world[10]),
                f32::from_bits(note.world[11]),
                f32::from_bits(shown[9]),
                f32::from_bits(shown[10]),
                f32::from_bits(shown[11]),
            ));
            if let Some(newest) = body.samples.last().filter(|_| ran) {
                // The body's path for the log's reader: the newest step end, where the node
                // would be with the body there.
                let (rotation, position) =
                    place(newest.centre, newest.rotation, sweep.centre_local);
                let there = moved_world(&note, rotation, position, scale);
                lines.push(format!(
                    "K\t{collision:08x}\t{:.6}\t{:.4}\t{:.4}\t{:.4}",
                    newest.time,
                    f32::from_bits(there[9]),
                    f32::from_bits(there[10]),
                    f32::from_bits(there[11]),
                ));
            }
        }
        if let Some(after) = after {
            moves.push((note.node, after));
        }
    }
    state
        .bodies
        .retain(|_, body| drawings <= body.used + FORGET_AFTER);
    if let Some(log) = state.log.as_mut() {
        // The wall clock, for the log only (the game's own clock isn't read here).
        let wall = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_micros());
        let _ = writeln!(
            log,
            "R\t{drawings}\t{wall}\t{carried}\t{step}\t{}",
            moves.len()
        );
        for line in &lines {
            let _ = writeln!(log, "{line}");
        }
        let _ = log.flush();
    }
    moves
}

/// Writes the bodies' nodes, then refreshes the nodes below each, recording into `written` before
/// any of the game's code runs on a node, so [`put_back`] can undo all of it.
fn write_moves(e: &mut Engine, moves: &[(u32, [u32; 12])], written: &mut Vec<Written>) {
    let mut seen = HashSet::new();
    for (node, after) in moves {
        if !seen.insert(*node) {
            continue;
        }
        let before: [u32; 13] = words(e, node + NODE_WORLD);
        set_words(e, node + NODE_WORLD, after);
        written.push(moved(e, *node, before));
    }
    for (node, _) in moves {
        refresh_below(e, *node, written, &mut seen);
    }
}

/// The record of a node whose world transform was `before` and is now what it holds; its bound
/// (when it has one) moved with it.
fn moved(e: &mut Engine, node: u32, before: [u32; 13]) -> Written {
    let after: [u32; 13] = words(e, node + NODE_WORLD);
    let bound = e.mem.u32(node + NODE_BOUND);
    let (bound_before, bound_after) = if bound != 0 {
        let old: [u32; 4] = words(e, bound);
        let centre = [0, 1, 2].map(|k| f32::from_bits(old[k]));
        let from = before.map(f32::from_bits);
        let to = after.map(f32::from_bits);
        let from_rotation: [f32; 9] = std::array::from_fn(|i| from[i]);
        let to_rotation: [f32; 9] = std::array::from_fn(|i| to[i]);
        let relative = multiply(&to_rotation, &transposed(&from_rotation));
        let offset: [f32; 3] = std::array::from_fn(|k| centre[k] - from[9 + k]);
        let turned = apply(&relative, offset);
        let mut new = old;
        for k in 0..3 {
            new[k] = (turned[k] + to[9 + k]).to_bits();
        }
        set_words(e, bound, &new);
        (old, new)
    } else {
        ([0; 4], [0; 4])
    };
    Written {
        node,
        world_before: before,
        world_after: Some(after),
        bound,
        bound_before,
        bound_after,
    }
}

/// The game's world update (`00a68bf0`) on every node below `node` that has no collision object
/// of its own, depth first.
///
/// A node whose class has its own world update (its vtable's `UpdateWorldData` isn't
/// `NiAVObject`'s `00a68c60`: a particle system in world space, a fixed-rotation `BSValueNode`,
/// a billboard, ...) is left as the original sets it, with everything below it.
fn refresh_below(e: &mut Engine, node: u32, written: &mut Vec<Written>, seen: &mut HashSet<u32>) {
    if e.vcall(node, AS_NODE_SLOT, &args![]).u32() == 0 {
        return;
    }
    let count = u32::from(e.mem.u16(node + NODE_CHILD_COUNT));
    for index in 0..count {
        let block = e.mem.u32(node + NODE_CHILDREN);
        let child = e.mem.u32(block.wrapping_add(4 * index));
        if child == 0 || e.mem.u32(child + NODE_COLLISION) != 0 || !plain_world_update(e, child) {
            continue;
        }
        if !seen.insert(child) {
            continue;
        }
        let before: [u32; 13] = words(e, child + NODE_WORLD);
        written.push(Written {
            node: child,
            world_before: before,
            world_after: None,
            bound: 0,
            bound_before: [0; 4],
            bound_after: [0; 4],
        });
        let slot = written.len() - 1;
        e.call(NODE_WORLD_UPDATE, &args![child]);
        written[slot] = moved(e, child, before);
        refresh_below(e, child, written, seen);
    }
}

/// Puts back what [`write_moves`] wrote, where it still holds what was written (a node the game's
/// world update was running on when it unwound: whatever it holds).
pub fn put_back(e: &mut Engine, written: &[Written]) {
    for w in written.iter().rev() {
        let ours = match w.world_after {
            None => true,
            Some(after) => words::<13>(e, w.node + NODE_WORLD) == after,
        };
        if ours {
            set_words(e, w.node + NODE_WORLD, &w.world_before);
        }
        if w.bound != 0
            && e.mem.u32(w.node + NODE_BOUND) == w.bound
            && words::<4>(e, w.bound) == w.bound_after
        {
            set_words(e, w.bound, &w.bound_before);
        }
    }
}

#[cfg(test)]
mod tests;
