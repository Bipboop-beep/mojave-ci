//! Sun shadows (port-added, not in the original; off by default): cascaded shadow maps drawn
//! from the sun out of the game's own world draws, looked up inside the game's lit shaders. Turned
//! on by `[nv-rs Display] bSunShadows=1` in the run's `Fallout.ini` or `NV_SUN_SHADOWS=1`
//! (`host::fixes::Choice::sun_shadows`); wgpu only, the real Direct3D 9 ignores it. Design:
//! `measure/newlight/SUN-SHADOWS-DESIGN.md`.
//!
//! **What casts.** At the scene's colour and depth clear ([`BEGIN_STATE`], after the camera's
//! words [`VIEW_STATE`]) the device starts a light list of the frame's world draws ([`Caster`]): a
//! vertex shader whose constant table names `ModelViewProj` (and no skinning matrices), depth test
//! and depth writes on, no blending, no vertex textures, not a face. Alpha-tested draws are
//! cut-outs ([`Cutout`]: drawn through their own pixel shader with the game's alpha test), in
//! every cascade ([`CUTOUT_CASCADES`]). The list ends at the game's depth-only clear ([`STATE`]): the
//! first-person arms and weapon after it cast nothing. At the next frame's scene clear each
//! caster's place in the world comes back from its `ModelViewProj`, that frame's frustum (rows x,
//! y and w) and the camera's rotation and place from the game's memory ([`world_of`], [`Frame`]).
//! The casters are kept across frames ([`Cache`]): what the game drew, while it is around the
//! camera (so objects behind the camera still cast), let go when it is gone (its buffers written or
//! released, or wholly in view and not drawn) or too far; the sky, clouds and far land never cast
//! ([`casts`]). Motion is decided place by place ([`Cache::mark_moves`], [`mover`]): a place that
//! came near a place of the same geometry drawn the frame before and not now moves, and is drawn
//! each frame over a copy of the still maps until it has stood still for [`SETTLE`] frames; copies
//! of one geometry (fence posts, poles, rocks) leaving and entering the view are no move. A still
//! map is drawn again only when it moved, the sun turned, or a still caster in it came, went or
//! moved; then each caster that touches it
//! ([`Cascade::touches`]) is drawn again, depth only, through its own converted vertex shader, with
//! `ModelViewProj`'s four registers replaced by the map's view of its place
//! ([`Cascade::world_to_light`]).
//!
//! **Cables** cast at their real weight. A geometry all of whose pieces ([`strands`]) are round
//! cables thinner than [`THIN_WIDTH`] or flat ribbons ([`Strand::ribbon`]: the game draws some
//! wires as alpha-tested strips 8 to 54 units wide with one or two cables in the texture; only a
//! cut-out whose texture is mostly clear, [`RIBBON_ALPHA`], so a fence or an opaque strip keeps
//! its shadow) is
//! drawn not into the depth maps but into a coverage map a cascade ([`THIN_SIZE`],
//! [`THIN_FORMAT`]): a round cable as quads along its centreline at least [`THIN_DRAWN`]
//! texels wide, carrying its share of each texel ([`thin_quads`]);
//! a ribbon (in the cascades cut-outs are drawn into) through its own pixel shader with its
//! texture's alpha read at the level the map's texel calls for (the cable's share of the texel),
//! its ribbons' triangles alone when the geometry has other pieces ([`Body::ribbon_tris`]),
//! over quads that carry its depth. The lookup takes away the sun by that share, spread over the
//! band the sun's own half-degree width makes at the cable's height above the receiver
//! ([`SUN_WIDTH`]): a faint soft line that fades the higher the cable hangs, never a solid
//! one-texel line or a broken one. A geometry that is cables and more (Goodsprings' telegraph
//! line: poles, crossbars and wires in one) has its round cables taken out ([`Body::solid`]): the
//! rest is drawn into the depth maps from an index list of its own. `NV_SUN_SHADOWS_THIN=solid`
//! (captures only) casts cables as any other caster.
//!
//! **The maps.** [`CASCADES`] cascades of [`SIZE`] texels a side (one texture array, a layer each)
//! split the camera's view from its near plane to [`FAR`] units by the practical scheme ([`splits`]:
//! Zhang et al., "Parallel-Split Shadow Maps", 2006, log/linear blend [`LAMBDA`]). Each covers the
//! bounding sphere of its slice (its size does not change as the camera turns) plus a margin, and
//! its centre moves in whole steps of [`GRID_TEXELS`] texels in the sun's space ([`place`]): edges
//! do not crawl as the camera moves (Valient, "Stable Rendering of Cascaded Shadow Maps",
//! ShaderX6), and the map stays valid until the centre crosses a step. Each map keeps the sun it
//! was drawn for ([`SunKeep`]) until the sun has turned far enough to move a shadow edge in it by
//! half its texel ([`turn_limit`]); one map a frame takes the new sun ([`sun_turns`]), so the
//! shadows glide with the sun instead of jumping. The steps count from a world point of the map's
//! own ([`Cascade::anchor`]), which becomes the map's centre when it takes a new sun: the texel
//! grid then turns about the ground the camera stands on, so a ground point keeps its place in
//! its texel to a few hundredths of one. (Counted from the world's origin, as before 2026-11-19,
//! every turn slid the grid by the turn times the distance to the origin: a texel or two at
//! Quarry Junction, so every shadow edge in a map jumped up to a texel each time it took the sun,
//! about every other frame for the nearest map: the maintainer's "jittery edges", report 012.)
//!
//! **How it shows.** In the game's own lighting: each lit shader gets a variant (`sm::wgsl`'s
//! `convert_with_sun`) in which every read of the sun's light colour (the pixel shader's
//! `PSLightColor`, or a grass vertex shader's `DiffuseColor`; one stage only) is multiplied by the
//! sun's visibility there ([`LOOKUP`], [`LOOKUP_VERTEX`]): soft-edged comparisons in the map of the
//! point's cascade, blended at the seams, faded at the far end. Shade keeps the ambient, lamps and
//! glow; the sky and what is drawn after the depth-only clear (the first-person arms and weapon,
//! drawn with their own camera; the image-space step, HUD and menus) are drawn as without the
//! shadows. A variant is made on a thread of its own; until it is there the plain pipeline draws.
//! `NV_SUN_SHADOWS=debug` instead lays a full-screen overlay over the scene at the depth-only
//! clear (an engineers' tool, never the shadows players see).
//!
//! **Off.** Nothing is recorded, read or made; the depth surfaces and pipelines are made as before
//! ([`enabled`] is read when the device is made), so the frame is what it was (GPU-tested). On wgpu
//! the player can switch them on and off while playing (`crate::scene_light::allow_switch`,
//! Shift+F11): the first time they are switched on their maps ([`map_bytes`]) are made on a thread
//! of the device's and the shadows start at the present after they are there, as a fresh start
//! has them; switched off, they draw nothing and the device keeps the maps and pipelines for the
//! rest of the run, so switching them on again makes nothing (GPU-tested against fresh starts).
//!
//! **Limits.** Characters (skinned) cast no shadow of ours yet (the game's own character shadows
//! stay); leaves, fronds and distant trees are not shadowed yet; objects the game has not drawn
//! since they came near (out of sight from the start) cast none until it does.

use std::sync::atomic::{AtomicU64, AtomicU8, AtomicUsize, Ordering};

use crate::scene_light;

/// The port-private `SetTransform` state (FourCC `NVSS`) that carries [`Frame`] in its 16 words,
/// recorded just after [`scene_light::STATE`] (whose words carry the frustum) before the game's
/// depth-only clear. No Direct3D 9 transform state has this number.
pub const STATE: u32 = u32::from_le_bytes(*b"NVSS");

/// The port-private `SetTransform` states recorded at a colour and depth clear (the scene's, before
/// the world is drawn) while the sun shadows are on: the camera's words ([`scene_light::Params`],
/// `NVSV`), then the frame's ([`Frame`], `NVSB`), from which the device writes the lookup the
/// lighting variants read this frame. No Direct3D 9 transform state has these numbers.
pub const VIEW_STATE: u32 = u32::from_le_bytes(*b"NVSV");
pub const BEGIN_STATE: u32 = u32::from_le_bytes(*b"NVSB");
/// The port-private `SetTransform` state recorded just before those two: the world the camera is
/// in ([`world_words`]). When it changes the casters kept are forgotten: a world space's places
/// overlap another's (Freeside's and the Strip's both start at the same cells), so a building of
/// the world left behind, kept because it is out of sight, would shade the new one (the Strip
/// after Freeside at noon, run pf-fs12g of 2026-11-17: 1,900 of Freeside's casters kept there).
pub const WORLD_STATE: u32 = u32::from_le_bytes(*b"NVSW");

/// The 16 words of [`WORLD_STATE`]: the world first ([`scene_light::GameView::world`]), the rest 0.
pub fn world_words(world: u32) -> [u32; 16] {
    let mut w = [0u32; 16];
    w[0] = world;
    w
}

/// Cascades and their sizes (texels a side): nearest first.
pub const CASCADES: usize = 4;
pub const SIZE: u32 = 2048;
/// How far the shadows reach (game units from the camera; about 143 m).
pub const FAR: f32 = 10000.0;
/// The practical split scheme's blend of logarithmic (1) and even (0) splits.
pub const LAMBDA: f32 = 0.75;
/// A cascade's centre moves in steps of this many texels.
pub const GRID_TEXELS: f64 = 64.0;
/// Half the depth range of every cascade (game units toward and away from the sun).
pub const DEPTH_RANGE: f64 = 16000.0;
/// The sun this low over the horizon (the up part of the unit vector toward it) casts no shadow
/// (shadows longer than about 33 times the caster's height).
pub const MIN_SUN_HEIGHT: f32 = 0.03;
/// How much of a sunlit, sun-facing pixel's colour a shadow takes away under a full sun.
pub const DARKNESS: f32 = 0.6;
/// The fade at the far end: the last part of the last cascade.
pub const FADE: f32 = 0.15;
/// The receiver is moved this many of its cascade's texels along its normal before the lookup
/// (normal offset), and the comparison allows this many texels of depth (constant bias).
pub const NORMAL_OFFSET: f32 = 1.5;
pub const DEPTH_BIAS: f32 = 1.0;
/// The depth pipeline's slope-scaled bias.
pub const SLOPE_BIAS: f32 = 2.0;
/// The most the depth allowance grows with a face's slope to the sun, in texels.
pub const SLOPE_MAX: f32 = 2.0;
/// The band where a cascade blends into the next, as a part of its depth range.
pub const BLEND: f32 = 0.1;
/// A caster wholly in view that the game has not drawn for this many frames is let go (it is gone);
/// one that misses a frame or two (the game's own fades, its culling's edges) stays in the maps.
pub const GRACE: u64 = 8;

/// The geometries' bodies a device keeps at most (one a geometry, those of buffers the game let go
/// dropped first): past it, all are forgotten and made again as they come. Not reached in play.
pub const BODIES: usize = 1 << 16;

static MODE: AtomicU8 = AtomicU8::new(0);
static BODY_LIMIT: AtomicUsize = AtomicUsize::new(0);
static BODIES_FORGOTTEN: AtomicU64 = AtomicU64::new(0);

/// Tests: the bodies kept at most ([`BODIES`]; 0: that), so a test can reach the limit.
#[doc(hidden)]
pub fn limit_bodies(limit: usize) {
    BODY_LIMIT.store(limit, Ordering::Relaxed);
}

/// The bodies kept at most ([`BODIES`], or a test's [`limit_bodies`]).
pub(crate) fn body_limit() -> usize {
    match BODY_LIMIT.load(Ordering::Relaxed) {
        0 => BODIES,
        n => n,
    }
}

/// Tests: how many times a device has forgotten every body at the limit (all devices, ever).
#[doc(hidden)]
pub fn bodies_forgotten() -> u64 {
    BODIES_FORGOTTEN.load(Ordering::Relaxed)
}

/// A device forgot every body at the limit.
pub(crate) fn forgot_bodies() {
    BODIES_FORGOTTEN.fetch_add(1, Ordering::Relaxed);
}

/// Turns the sun shadows on or off for devices made from now on (the host, from the run's choice),
/// and for the frames the game draws from now on (the platform records their words only while they
/// are on; while the switch is allowed, `crate::scene_light::switch_due` turns them at a `Present`).
pub fn enable(on: bool) {
    MODE.store(u8::from(on), Ordering::Relaxed);
}

/// Turns them on with the debug step for devices made from now on (tests; a run asks by
/// `NV_SUN_SHADOWS=debug`, [`debug_step`]).
pub fn enable_debug() {
    MODE.store(2, Ordering::Relaxed);
}

/// Whether devices made now draw sun shadows.
pub fn enabled() -> bool {
    MODE.load(Ordering::Relaxed) != 0
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(a: [f64; 3]) -> [f64; 3] {
    let l = dot3(a, a).sqrt();
    a.map(|v| v / l)
}

fn wide(a: [f32; 3]) -> [f64; 3] {
    a.map(f64::from)
}

/// A 4x4 matrix, row by row (a point is a column: `out[i] = row i . (x, y, z, 1)`).
pub type M4 = [[f64; 4]; 4];

pub fn mul(a: &M4, b: &M4) -> M4 {
    let mut o = [[0.0; 4]; 4];
    for (i, row) in o.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    o
}

pub fn apply(m: &M4, p: [f64; 3]) -> [f64; 4] {
    std::array::from_fn(|i| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3])
}

/// One frame's camera and sun beside [`scene_light::Params`], as the host reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The camera's world rotation, row by row (Gamebryo: column 0 the view direction, column 1
    /// up, column 2 right).
    pub rotate: [f32; 9],
    /// The camera's place in the world.
    pub position: [f32; 3],
    /// Toward the sun in the world (z up), unit length.
    pub to_sun: [f32; 3],
    /// The sun's strength ([`scene_light::Params::shadow`]), above 0.
    pub strength: f32,
}

impl Frame {
    /// The frame's camera and sun; none when there is no sun to cast shadows (indoors, night, a
    /// dark sun, the sun too low) or the camera is not usable.
    pub fn from_game(g: &scene_light::GameView) -> Option<Frame> {
        let view = scene_light::Params::from_game(g)?;
        let to_sun = g.to_sun?;
        let usable = g.rotate.iter().chain(&g.position).all(|v| v.is_finite());
        let len = (to_sun[0] * to_sun[0] + to_sun[1] * to_sun[1] + to_sun[2] * to_sun[2]).sqrt();
        if !usable || view.shadow <= 0.0 || !len.is_finite() || len <= 1e-6 {
            return None;
        }
        let to_sun = to_sun.map(|v| v / len);
        if to_sun[2] < MIN_SUN_HEIGHT {
            return None;
        }
        Some(Frame {
            rotate: g.rotate,
            position: g.position,
            to_sun,
            strength: view.shadow,
        })
    }

    /// The 16 words of the `SetTransform` matrix ([`STATE`]).
    pub fn to_words(&self) -> [u32; 16] {
        let mut f = [0.0f32; 16];
        f[..9].copy_from_slice(&self.rotate);
        f[9..12].copy_from_slice(&self.position);
        f[12..15].copy_from_slice(&self.to_sun);
        f[15] = self.strength;
        f.map(f32::to_bits)
    }

    /// [`Frame::to_words`] read back; none when they are not usable.
    pub fn from_words(w: &[u32]) -> Option<Frame> {
        if w.len() != 16 {
            return None;
        }
        let f: Vec<f32> = w.iter().map(|&x| f32::from_bits(x)).collect();
        let frame = Frame {
            rotate: std::array::from_fn(|i| f[i]),
            position: [f[9], f[10], f[11]],
            to_sun: [f[12], f[13], f[14]],
            strength: f[15],
        };
        let len = frame.to_sun.iter().map(|v| v * v).sum::<f32>().sqrt();
        let usable = f.iter().all(|v| v.is_finite())
            && (len - 1.0).abs() < 1e-3
            && frame.to_sun[2] >= MIN_SUN_HEIGHT
            && frame.strength > 0.0
            && frame.strength <= 1.0;
        usable.then_some(frame)
    }

    /// The camera's axes in the world: right, up, ahead (view x, y, z).
    pub fn axes(&self) -> [[f64; 3]; 3] {
        let col = |i: usize| {
            [
                f64::from(self.rotate[i]),
                f64::from(self.rotate[3 + i]),
                f64::from(self.rotate[6 + i]),
            ]
        };
        [col(2), col(1), col(0)]
    }
}

/// The view depths that split the cascades, from `near` to `far` (the practical scheme: each split
/// a blend by [`LAMBDA`] of the logarithmic and the even split).
pub fn splits(near: f32, far: f32) -> [f32; CASCADES + 1] {
    let mut s = [near; CASCADES + 1];
    for (i, v) in s.iter_mut().enumerate().skip(1) {
        let t = i as f32 / CASCADES as f32;
        let log = near * (far / near).powf(t);
        let even = near + (far - near) * t;
        *v = LAMBDA * log + (1.0 - LAMBDA) * even;
    }
    s[CASCADES] = far;
    s
}

/// The sphere around the camera's view between depths `zn` and `zf` (`frustum`: left, right,
/// bottom, top at unit distance): its centre in view space and its radius. The centre is on the
/// slice's own axis, where the sphere through the slice's far corners and near corners is least;
/// it depends on the frustum alone, so it does not change as the camera turns.
pub fn slice_sphere(frustum: [f32; 4], zn: f32, zf: f32) -> ([f64; 3], f64) {
    let [l, r, b, t] = frustum.map(f64::from);
    let (zn, zf) = (f64::from(zn), f64::from(zf));
    // The slice's axis: through the middle of the frustum at each depth.
    let (mx, my) = ((l + r) / 2.0, (b + t) / 2.0);
    // Half diagonal at unit distance (the corner farthest from the axis).
    let hx = (r - l) / 2.0;
    let hy = (t - b) / 2.0;
    let h2 = hx * hx + hy * hy;
    // The centre at depth c on the axis is as far from the near corners as from the far ones:
    // (c - zn)^2 (1 + m2) + zn^2 h2 = (zf - c)^2 (1 + m2) + zf^2 h2, measured along the axis.
    let m2 = mx * mx + my * my;
    let k = 1.0 + m2;
    let mut c = (zf * zf * (k + h2) - zn * zn * (k + h2)) / (2.0 * k * (zf - zn));
    // Past the far end, the far corners alone bound it.
    c = c.clamp(zn, zf);
    let centre = [mx * c, my * c, c];
    let mut radius = 0.0f64;
    for z in [zn, zf] {
        for x in [l, r] {
            for y in [b, t] {
                let d = [x * z - centre[0], y * z - centre[1], z - centre[2]];
                radius = radius.max(dot3(d, d).sqrt());
            }
        }
    }
    (centre, radius)
}

/// The sun's basis: x and y across the map, z from the sun toward the ground. Its x is level with
/// the world's north (or east, for a sun nearly due north or south), so the maps do not turn as
/// the camera does. Left-handed, as the camera's view (x right, y up, z ahead: x cross y = -z), so a
/// face's winding seen from the sun is as seen from the camera and the draw's own culling holds.
pub fn basis(to_sun: [f64; 3]) -> [[f64; 3]; 3] {
    let z = normalize(to_sun.map(|v| -v));
    let reference = if z[1].abs() > 0.95 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let x = normalize(cross(reference, z));
    let y = cross(x, z);
    [x, y, z]
}

/// One cascade as drawn: its slice of the view, its texel and step in game units, its centre in
/// whole steps of the sun's space (what decides whether the map drawn last is still good) and
/// the matrix from the camera's view space to the map's clip space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cascade {
    pub near: f32,
    pub far: f32,
    pub size: u32,
    pub radius: f64,
    pub texel: f64,
    pub step: f64,
    pub origin: [i64; 3],
    pub view_to_light: M4,
    /// The sun's basis it was placed in ([`basis`]) and its half width in game units.
    pub basis: [[f64; 3]; 3],
    pub half: f64,
    /// Its depth range: half its depth along the sun's rays, game units ([`DEPTH_RANGE`]; the far
    /// map's [`FAR_DEPTH`]).
    pub depth: f64,
    /// The world point its whole steps count from: its centre along the sun's axis `k` is
    /// `basis[k] . anchor + origin[k] * step` ([`Cascade::plane`]). Kept while the sun is, and
    /// moved to the map's own centre ([`Cascade::centre`]) when the map takes a new sun, so the
    /// texel grid turns about the ground round the camera, not about the world's origin.
    pub anchor: [f64; 3],
}

/// An object's place in the world: its object space to the world, rows x, y, z (the point a
/// column, the last column the translation).
pub type World = [[f64; 4]; 3];

impl Cascade {
    /// Its centre along the sun's axis `k` (game units from the world's origin): the anchor's
    /// there plus its whole steps.
    pub fn plane(&self, k: usize) -> f64 {
        dot3(self.basis[k], self.anchor) + self.origin[k] as f64 * self.step
    }

    /// Its snapped centre in the world: the anchor moved by its whole steps along the sun's axes.
    pub fn centre(&self) -> [f64; 3] {
        std::array::from_fn(|i| {
            self.anchor[i]
                + (0..3)
                    .map(|k| self.origin[k] as f64 * self.step * self.basis[k][i])
                    .sum::<f64>()
        })
    }

    /// The matrix from the view space of a camera with `axes` (right, up, ahead) at `position` to
    /// this map's clip space: the camera's axes into the world (relative to the camera), the
    /// sun's basis, less the snapped centre (relative to the camera), scaled into clip space. A map
    /// kept from an earlier frame is looked up through this frame's camera so.
    #[allow(clippy::needless_range_loop)]
    pub fn view_to_light_for(&self, axes: [[f64; 3]; 3], position: [f64; 3]) -> M4 {
        let mut m = [[0.0; 4]; 4];
        for k in 0..3 {
            let from_anchor: [f64; 3] = std::array::from_fn(|i| position[i] - self.anchor[i]);
            let offset = dot3(self.basis[k], from_anchor) - self.origin[k] as f64 * self.step;
            let (scale, add) = if k < 2 {
                (1.0 / self.half, 0.0)
            } else {
                (0.5 / self.depth, 0.5)
            };
            for (v, axis) in axes.iter().enumerate() {
                m[k][v] = dot3(self.basis[k], *axis) * scale;
            }
            m[k][3] = offset * scale + add;
        }
        m[3] = [0.0, 0.0, 0.0, 1.0];
        m
    }

    /// Whether a sphere in the world (`centre`, `radius`) can cast into this map: it overlaps the
    /// map's square across the sun's rays (at any depth along them).
    pub fn touches(&self, centre: [f64; 3], radius: f64) -> bool {
        (0..2).all(|k| (dot3(self.basis[k], centre) - self.plane(k)).abs() <= self.half + radius)
    }

    /// The matrix that takes an object placed at `w` in the world into this map's clip space (rows
    /// x, y, depth, w), for its `ModelViewProj` registers.
    #[allow(clippy::needless_range_loop)]
    pub fn world_to_light(&self, w: &World) -> [[f32; 4]; 4] {
        let mut m = [[0.0f32; 4]; 4];
        for k in 0..3 {
            let (scale, add) = if k < 2 {
                (1.0 / self.half, 0.0)
            } else {
                (0.5 / self.depth, 0.5)
            };
            let b = self.basis[k];
            for j in 0..4 {
                let v = b[0] * w[0][j] + b[1] * w[1][j] + b[2] * w[2][j];
                let v = if j == 3 {
                    (v - self.plane(k)) * scale + add
                } else {
                    v * scale
                };
                m[k][j] = v as f32;
            }
        }
        m[3] = [0.0, 0.0, 0.0, 1.0];
        m
    }
}

/// A radius rounded up to the next power of 1.05, so a frustum that wobbles in the last digits
/// keeps its maps.
fn round_radius(r: f64) -> f64 {
    let step = 1.05f64.ln();
    ((r.ln() / step).ceil() * step).exp()
}

/// The point of the grid of whole `step`s along the sun's axes `b` (counted from the world's
/// origin) nearest `p`: a map's first anchor, so a map that has never taken a new sun lies on the
/// same texel grid as it did before anchors (shadow edges and cable bands as before).
fn on_world_grid(p: [f64; 3], b: [[f64; 3]; 3], step: f64) -> [f64; 3] {
    let n: [f64; 3] = std::array::from_fn(|k| (dot3(b[k], p) / step).round() * step);
    std::array::from_fn(|i| (0..3).map(|k| n[k] * b[k][i]).sum())
}

/// Cascade `i` for the camera (`frustum` left, right, bottom, top; `axes` right, up, ahead in the
/// world; `position` in the world) and the sun's basis `b`, between view depths `zn` and `zf`, its
/// whole steps counted from `anchor` (none: a map drawn the first time, from the world grid point
/// nearest its centre, [`on_world_grid`]).
#[allow(clippy::too_many_arguments)]
pub fn place(
    i: usize,
    frustum: [f32; 4],
    zn: f32,
    zf: f32,
    axes: [[f64; 3]; 3],
    position: [f64; 3],
    b: [[f64; 3]; 3],
    anchor: Option<[f64; 3]>,
) -> Cascade {
    let _ = i;
    let size = SIZE;
    let (centre_view, radius) = slice_sphere(frustum, zn, zf);
    let radius = round_radius(radius);
    // texel = 2 * half / size, half = radius + step, step = GRID_TEXELS * texel.
    let texel = 2.0 * radius / (f64::from(size) - 2.0 * GRID_TEXELS);
    let step = GRID_TEXELS * texel;
    let half = radius + step;
    // The centre in the world, then in the sun's space, then in whole steps.
    let rel: [f64; 3] = std::array::from_fn(|k| {
        axes[0][k] * centre_view[0] + axes[1][k] * centre_view[1] + axes[2][k] * centre_view[2]
    });
    let world: [f64; 3] = std::array::from_fn(|k| position[k] + rel[k]);
    let anchor = anchor.unwrap_or_else(|| on_world_grid(world, b, step));
    let from_anchor: [f64; 3] = std::array::from_fn(|k| world[k] - anchor[k]);
    let origin: [i64; 3] = std::array::from_fn(|k| (dot3(b[k], from_anchor) / step).round() as i64);
    let mut c = Cascade {
        near: zn,
        far: zf,
        size,
        radius,
        texel,
        step,
        origin,
        view_to_light: [[0.0; 4]; 4],
        basis: b,
        half,
        depth: DEPTH_RANGE,
        anchor,
    };
    c.view_to_light = c.view_to_light_for(axes, position);
    c
}

/// Where a caster drawn with `mvp` (its `ModelViewProj` registers: rows of clip x, y, z, w) by a
/// camera of `frustum` (left, right, bottom, top), `axes` (right, up, ahead) and `position` is in
/// the world. The object's view space comes from rows x, y and w alone (`x_v = (r - l) / 2 x +
/// (r + l) / 2 w`, the same for y, `z_v = w`): no inverse of the projection, no near or far plane,
/// nothing from the depth row's rounding; then the camera's axes and place.
pub fn world_of(
    mvp: &[[f32; 4]; 4],
    frustum: [f32; 4],
    axes: [[f64; 3]; 3],
    position: [f64; 3],
) -> World {
    let [l, r, b, t] = frustum.map(f64::from);
    let row = |i: usize| mvp[i].map(f64::from);
    let (x, y, w) = (row(0), row(1), row(3));
    let view: [[f64; 4]; 3] = [
        std::array::from_fn(|k| (r - l) / 2.0 * x[k] + (r + l) / 2.0 * w[k]),
        std::array::from_fn(|k| (t - b) / 2.0 * y[k] + (t + b) / 2.0 * w[k]),
        w,
    ];
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let v = axes[0][i] * view[0][j] + axes[1][i] * view[1][j] + axes[2][i] * view[2][j];
            if j == 3 {
                v + position[i]
            } else {
                v
            }
        })
    })
}

/// A point of object space placed by `w`.
pub fn place_point(w: &World, p: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| w[i][0] * p[0] + w[i][1] * p[1] + w[i][2] * p[2] + w[i][3])
}

/// The largest stretch of `w` (the longest of its three axes), for a bounding sphere's radius.
pub fn stretch(w: &World) -> f64 {
    (0..3)
        .map(|j| (0..3).map(|i| w[i][j] * w[i][j]).sum::<f64>().sqrt())
        .fold(0.0, f64::max)
}

/// Two places of one object that are the same (the camera's rounding between frames aside: a
/// hundredth of a unit, a ten-thousandth of the scale).
pub fn same_place(a: &World, b: &World) -> bool {
    same_place_within(a, b, 0.05)
}

/// [`same_place`] with its places within `slack` game units of each other.
pub fn same_place_within(a: &World, b: &World, slack: f64) -> bool {
    let s = stretch(a).max(1.0);
    (0..3).all(|i| {
        (0..3).all(|j| (a[i][j] - b[i][j]).abs() <= 1e-4 * s) && (a[i][3] - b[i][3]).abs() <= slack
    })
}

/// How near two places of a far caster `distance` units from the camera are the same: a millionth
/// of the distance (the game's f32 matrices round that far out), at least as near ones.
pub fn far_slack(distance: f64) -> f64 {
    (1e-6 * distance).max(0.05)
}

/// A caster larger than this (game units of radius) casts nothing: the sky's dome, the far land's
/// blocks.
pub const MAX_CASTER_RADIUS: f64 = 12000.0;
/// A caster around the camera larger than this, placed at the camera, casts nothing either (a
/// piece of the sky).
pub const MAX_AROUND_CAMERA: f64 = 2000.0;
/// How near the camera (game units) an object's own origin is when the sky places it: the sky's
/// root stands at the camera every frame (the trace: the sun disc's world place is the camera's
/// plus its local place), so its pieces have their origin there; a building's origin is where
/// it stands.
pub const SKY_ORIGIN: f64 = 16.0;

/// Whether an object placed by `w` with object-space bounds `local` casts: not the sky (larger
/// than [`MAX_AROUND_CAMERA`], round the camera at `camera` and placed at it) and not larger than
/// the maps reach. A building the camera stands inside the bounding sphere of (a tower, a casino,
/// the station the player walks on: Lucky 38's tower from the plaza, run pf-s12a) still casts.
pub fn casts(w: &World, local: ([f64; 3], f64), camera: [f64; 3]) -> bool {
    let c = place_point(w, local.0);
    let r = local.1 * stretch(w);
    let d = [c[0] - camera[0], c[1] - camera[1], c[2] - camera[2]];
    let around = dot3(d, d).sqrt() < r;
    let o = [
        w[0][3] - camera[0],
        w[1][3] - camera[1],
        w[2][3] - camera[2],
    ];
    let at_camera = dot3(o, o).sqrt() <= SKY_ORIGIN;
    r <= MAX_CASTER_RADIUS && !(around && at_camera && r > MAX_AROUND_CAMERA)
}

/// The far map ([`far_place`]): one map past the cascades, for the land and the large objects
/// (LOD terrain and blocks, hills, towers, houses): its size in texels, its half width (game
/// units, about 930 m each way: a 64-unit texel), its half depth along the sun's rays (at least
/// the half width over the sine of the lowest sun the light takes, 10 degrees: ground the map
/// reaches across is never past its depth, review of #715), the step its centre snaps to (in
/// texels; the map is drawn again when the camera crosses one).
pub const FAR_SIZE: u32 = 2048;
pub const FAR_HALF: f64 = 65536.0;
pub const FAR_DEPTH: f64 = 393_216.0;
pub const FAR_STEP_TEXELS: f64 = 64.0;
/// Where the far shadows fade out: from this part of the half width to [`FAR_EDGE_END`], measured
/// from the camera (not the snapped centre: the fade does not move when the map does), across the
/// map and along its depth.
pub const FAR_EDGE: f32 = 0.8;
pub const FAR_EDGE_END: f32 = 0.9375;
/// How tall the far map's casters stand over the ground they shade, for its sun-turn rule (hills,
/// mesas: [`SHADOW_REACH`] is a pole's), the frames at least between two of its redraws, and the
/// frames one redraw is spread over (a part of its casters a frame into a second map, then the two
/// swapped: no frame draws it whole).
pub const FAR_REACH: f64 = 6000.0;
pub const FAR_MIN_FRAMES: u64 = 8;
pub const FAR_SLICES: u32 = 4;
/// The frames a finished far redraw is blended in over, from the map before (no step where the
/// two differ: the sun turned, the camera crossed a step); a far turn this many times past its
/// limit (a wait, a sleep) is drawn at once, whatever the frames since the last.
pub const FAR_FADE_FRAMES: u32 = 4;
pub const FAR_OVERDUE: f64 = 4.0;
/// The far map's most depth allowance for a face's slope to the sun, in texels (its casters are
/// coarse land and large buildings drawn from the receivers' own geometry: the cascades' two
/// texels of its 64 units lifted shadows off building feet).
pub const FAR_SLOPE_MAX: f32 = 1.0;
/// The far map's casters: radius at least this (a tree, a rock, a house, a land block: about eight
/// of its texels across; smaller things cast nothing a far map's texel could show) and at most this
/// (beyond: the sky's, whatever its place).
pub const FAR_MIN_RADIUS: f64 = 250.0;
pub const FAR_MAX_RADIUS: f64 = 100_000.0;

/// The far map for a camera at `position` and the sun's basis `b`: [`FAR_HALF`] round the camera,
/// its centre snapped to [`FAR_STEP_TEXELS`] steps in the sun's space, counted from `anchor` (none:
/// a map drawn the first time, on the world grid; as [`place`]).
pub fn far_place(position: [f64; 3], b: [[f64; 3]; 3], anchor: Option<[f64; 3]>) -> Cascade {
    let texel = 2.0 * FAR_HALF / f64::from(FAR_SIZE);
    let step = FAR_STEP_TEXELS * texel;
    let anchor = anchor.unwrap_or_else(|| on_world_grid(position, b, step));
    let from_anchor: [f64; 3] = std::array::from_fn(|k| position[k] - anchor[k]);
    let origin: [i64; 3] = std::array::from_fn(|k| (dot3(b[k], from_anchor) / step).round() as i64);
    Cascade {
        near: FAR,
        far: f32::INFINITY,
        size: FAR_SIZE,
        radius: FAR_HALF,
        texel,
        step,
        origin,
        view_to_light: [[0.0; 4]; 4],
        basis: b,
        half: FAR_HALF,
        depth: FAR_DEPTH,
        anchor,
    }
}

/// The anchor a map counts its steps from this frame: when it takes a new sun (`turned`), the
/// centre of the map drawn last (`drawn`; none drawn: none, the map anchors on the world grid,
/// [`on_world_grid`]);
/// else the one it `kept`. So the grid turns about the ground round the camera, and between turns
/// it only moves by whole steps from a fixed point: a ground point keeps its place in its texel.
pub fn next_anchor(
    turned: bool,
    drawn: Option<&Cascade>,
    kept: Option<[f64; 3]>,
) -> Option<[f64; 3]> {
    if turned {
        drawn.map(Cascade::centre)
    } else {
        kept
    }
}

/// The cascades for a camera (`frustum`, view depths `s`, `axes`, `position`): each with the sun its
/// map keeps (`keep`, the direction toward the sun `to_sun` before its first) and its anchor
/// ([`next_anchor`] from `turned`, `drawn` and `anchors`, which keep the anchor each map took).
#[allow(clippy::too_many_arguments)]
pub fn place_cascades(
    frustum: [f32; 4],
    s: &[f32; CASCADES + 1],
    axes: [[f64; 3]; 3],
    position: [f64; 3],
    keep: &[SunKeep; CASCADES],
    to_sun: [f32; 3],
    turned: [bool; CASCADES],
    drawn: &[Option<Cascade>; CASCADES],
    anchors: &mut [Option<[f64; 3]>; CASCADES],
) -> [Cascade; CASCADES] {
    std::array::from_fn(|i| {
        let anchor = next_anchor(turned[i], drawn[i].as_ref(), anchors[i]);
        let b = basis(keep[i].direction(to_sun));
        let c = place(i, frustum, s[i], s[i + 1], axes, position, b, anchor);
        anchors[i] = Some(c.anchor);
        c
    })
}

/// Which of the [`FAR_SLICES`] frames of a far redraw draws a geometry (by its buffers' numbers
/// and its range: every place of it in the same frame, whatever order the cache keeps them in).
pub(crate) fn far_slice(k: &GeoKey) -> u32 {
    let mixed = k.streams[0].0 ^ k.index.0.rotate_left(17) ^ u64::from(k.start).rotate_left(31);
    (mixed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 61) as u32 % FAR_SLICES
}

/// Whether an object placed by `w` with object-space bounds `local` casts into the far map: large
/// ([`FAR_MIN_RADIUS`] to [`FAR_MAX_RADIUS`]: the land past the cascades, which [`casts`] leaves
/// out of them, among it) and not the sky (as [`casts`] tells it).
pub fn far_casts(w: &World, local: ([f64; 3], f64), camera: [f64; 3]) -> bool {
    let r = local.1 * stretch(w);
    let c = place_point(w, local.0);
    let d = [c[0] - camera[0], c[1] - camera[1], c[2] - camera[2]];
    let o = [
        w[0][3] - camera[0],
        w[1][3] - camera[1],
        w[2][3] - camera[2],
    ];
    let sky = dot3(d, d).sqrt() < r && dot3(o, o).sqrt() <= SKY_ORIGIN && r > MAX_AROUND_CAMERA;
    (FAR_MIN_RADIUS..=FAR_MAX_RADIUS).contains(&r) && !sky
}

/// The sphere around object-space points (the middle of their box and the half diagonal); none
/// without points or with points that are not numbers.
pub fn bounds(points: impl Iterator<Item = [f32; 3]>) -> Option<([f64; 3], f64)> {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    let mut any = false;
    for p in points {
        if !p.iter().all(|v| v.is_finite()) {
            return None;
        }
        for k in 0..3 {
            lo[k] = lo[k].min(f64::from(p[k]));
            hi[k] = hi[k].max(f64::from(p[k]));
        }
        any = true;
    }
    if !any {
        return None;
    }
    let centre = std::array::from_fn(|k| (lo[k] + hi[k]) / 2.0);
    let d: [f64; 3] = std::array::from_fn(|k| (hi[k] - lo[k]) / 2.0);
    Some((centre, dot3(d, d).sqrt()))
}

/// A strand narrower than this (game units) is thin: a cable or a wire. The sun is half a degree
/// wide, so a few hundred units under a cable its shadow's soft edge is wider than the cable itself
/// (about 0.009 x the distance): the real shadow is a faint smear, while a depth map draws it as a
/// solid band (or, under a texel wide, as a broken line that crawls). Thin casters are drawn into
/// their own coverage maps instead ([`Thin`]), at their real weight.
pub const THIN_WIDTH: f64 = 7.0;
/// ... and longer than this many times its width (a peg or a bolt is no cable).
pub const THIN_LENGTH: f64 = 20.0;
/// A strand's centreline has a point about this many game units apart (at most [`STRAND_POINTS`]).
pub const STRAND_STEP: f64 = 48.0;
pub const STRAND_POINTS: usize = 33;
/// A geometry is split into pieces only when its area over its longest side is under this many
/// round cables of [`THIN_WIDTH`] side by side ([`Body::of`]).
pub const MANY_CABLES: f64 = 16.0;

/// One connected piece of a caster's surface seen as a strand: its centreline end to end (object
/// space), its width (twice the mean distance of its corners from the centreline: a round cable's
/// diameter, a flat strip's width), its length and its area.
#[derive(Clone, Debug, PartialEq)]
pub struct Strand {
    pub line: Vec<[f32; 3]>,
    pub width: f64,
    pub length: f64,
    pub area: f64,
    /// Its number among the pieces ([`pieces`]).
    pub piece: u32,
}

impl Strand {
    /// Whether it is a cable ([`THIN_WIDTH`], [`THIN_LENGTH`]).
    pub fn thin(&self) -> bool {
        self.width < THIN_WIDTH && self.length > THIN_LENGTH * self.width
    }

    /// Whether it is a ribbon: a flat strip (its area under [`FLAT`] times its length by its width;
    /// a round tube's is about pi) narrower than [`RIBBON_WIDTH`] and longer than [`RIBBON_LENGTH`]
    /// times its width: what the game draws a cable as, with the cable in its texture's alpha.
    pub fn ribbon(&self) -> bool {
        self.width < RIBBON_WIDTH
            && self.length > RIBBON_LENGTH * self.width
            && self.area < FLAT * self.length * self.width
    }
}

/// A ribbon ([`Strand::ribbon`]) is narrower than this (game units: the cut-out cable strips the
/// dump tool measured on the Goodsprings and Strip routes are 8 to 54 wide, opaque strips of the
/// same shape up to 118: the width alone does
/// not tell a cable from a fence; [`RIBBON_ALPHA`] does) ...
pub const RIBBON_WIDTH: f64 = 64.0;
/// ... longer than this many times its width ...
pub const RIBBON_LENGTH: f64 = 8.0;
/// ... and flat: its area under this many times its length by its width (one side 1, both 2, a
/// round tube about 3).
pub const FLAT: f64 = 2.5;
/// A geometry of cables may hold small other pieces (insulators, clamps, a pole top's bolts) of
/// at most this part of its area; they cast with it as cables do.
pub const BITS: f64 = 0.1;
/// A cut-out of ribbons is drawn as cables only when its texture's mean alpha (its smallest level:
/// the alpha averaged over the whole texture, which a ribbon's strip runs along) is under this.
/// Measured with the dump tool (2026-11-17): Goodsprings' telegraph wires 0.255, the Strip's wire
/// strips 0.333; strips of ribbon shape the old rule took for cables but whose texture is opaque
/// (the Strip: one 118 wide, one 77 wide, mean alpha 1.0) and other cut-outs 0.43 and up. A fence,
/// a grille or a banner (about half its texels opaque or more) keeps its cut-out shadow in the
/// depth maps, as before.
pub const RIBBON_ALPHA: f32 = 0.4;

/// Whether a cut-out of ribbons whose texture's mean alpha is `mean` ([`RIBBON_ALPHA`]; not a
/// number: not known) is drawn as cables.
pub fn ribbon_texture(mean: f32) -> bool {
    mean < RIBBON_ALPHA
}

/// The mean alpha of a texture level's bytes as uploaded (`format`, `width` x `height` texels;
/// block formats in 4 x 4 blocks): 8-bit four-channel and the three alpha block formats; none for
/// any other format, or a level over 64 x 64 (only small levels are read: the smallest of a texture
/// is its mean).
pub fn mean_alpha(
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
    bytes: &[u8],
) -> Option<f32> {
    use wgpu::TextureFormat as T;
    if width == 0 || height == 0 || width > 64 || height > 64 {
        return None;
    }
    let (w, h) = (width as usize, height as usize);
    match format {
        T::Bgra8Unorm | T::Rgba8Unorm | T::Bgra8UnormSrgb | T::Rgba8UnormSrgb => {
            let px = bytes.get(..w * h * 4)?;
            let sum: u32 = px.chunks_exact(4).map(|p| u32::from(p[3])).sum();
            Some(sum as f32 / (255.0 * (w * h) as f32))
        }
        T::Bc1RgbaUnorm | T::Bc2RgbaUnorm | T::Bc3RgbaUnorm => {
            let size = if format == T::Bc1RgbaUnorm { 8 } else { 16 };
            let (bw, bh) = (w.div_ceil(4), h.div_ceil(4));
            let blocks = bytes.get(..bw * bh * size)?;
            let mut sum = 0.0f64;
            let mut n = 0usize;
            for (b, block) in blocks.chunks_exact(size).enumerate() {
                let (bx, by) = (b % bw, b / bw);
                let alpha = block_alpha(format, block);
                for (t, a) in alpha.iter().enumerate() {
                    // Texels of a block past the level's edge (a level under 4 wide) are not its.
                    if bx * 4 + t % 4 < w && by * 4 + t / 4 < h {
                        sum += f64::from(*a);
                        n += 1;
                    }
                }
            }
            (n > 0).then(|| (sum / n as f64) as f32)
        }
        _ => None,
    }
}

/// A 4 x 4 block's sixteen alphas (0 to 1), texel by texel, row by row.
fn block_alpha(format: wgpu::TextureFormat, b: &[u8]) -> [f32; 16] {
    use wgpu::TextureFormat as T;
    match format {
        // One bit: a block whose first colour is not above its second has a clear index 3.
        T::Bc1RgbaUnorm => {
            let c0 = u16::from_le_bytes([b[0], b[1]]);
            let c1 = u16::from_le_bytes([b[2], b[3]]);
            let bits = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
            std::array::from_fn(|t| {
                let i = (bits >> (2 * t)) & 3;
                if c0 <= c1 && i == 3 {
                    0.0
                } else {
                    1.0
                }
            })
        }
        // Four bits a texel.
        T::Bc2RgbaUnorm => {
            let bits = u64::from_le_bytes(b[..8].try_into().expect("eight bytes"));
            std::array::from_fn(|t| ((bits >> (4 * t)) & 15) as f32 / 15.0)
        }
        // Two end alphas and three-bit indices between them.
        _ => {
            let (a0, a1) = (f32::from(b[0]) / 255.0, f32::from(b[1]) / 255.0);
            let mut word = [0u8; 8];
            word[..6].copy_from_slice(&b[2..8]);
            let bits = u64::from_le_bytes(word);
            std::array::from_fn(|t| {
                let i = ((bits >> (3 * t)) & 7) as u8;
                match (i, b[0] > b[1]) {
                    (0, _) => a0,
                    (1, _) => a1,
                    (i, true) => (f32::from(8 - i) * a0 + f32::from(i - 1) * a1) / 7.0,
                    (6, false) => 0.0,
                    (7, false) => 1.0,
                    (i, false) => (f32::from(6 - i) * a0 + f32::from(i - 1) * a1) / 5.0,
                }
            })
        }
    }
}

/// The caster's triangles (object-space corners) split into connected pieces (corners welded by
/// place, so a seam in the vertex list does not split a cable; degenerate triangles, which join
/// a strip's runs, join nothing), each as a [`Strand`]. Its centreline follows the piece along its
/// surface: the corners' distances over the surface from one end (the corner furthest from any
/// other), in [`STRAND_STEP`] steps, each step's corners' middle a point (a sagging cable, or one
/// that turns at a junction, kept); a piece that branches has steps whose corners lie far from
/// their middle, so its width comes out wide.
pub fn strands(triangles: &[[[f32; 3]; 3]]) -> Vec<Strand> {
    pieces(triangles).0
}

/// [`strands`], with each triangle's piece ([`Strand::piece`]; `u32::MAX` for one left out: degenerate or
/// not a number).
pub fn pieces(triangles: &[[[f32; 3]; 3]]) -> (Vec<Strand>, Vec<u32>) {
    let mut ids = crate::fxhash::Map::<[i64; 3], u32>::default();
    let mut at: Vec<[f64; 3]> = Vec::new();
    let mut parent: Vec<u32> = Vec::new();
    fn root(parent: &mut [u32], mut i: u32) -> u32 {
        while parent[i as usize] != i {
            let up = parent[parent[i as usize] as usize];
            parent[i as usize] = up;
            i = up;
        }
        i
    }
    let area_of = |t: &[[f64; 3]; 3]| {
        let e1 = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
        let e2 = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
        let n = cross(e1, e2);
        0.5 * dot3(n, n).sqrt()
    };
    // Each triangle kept: its corners' places and their welded numbers, its area.
    let mut kept: Vec<([u32; 3], f64, usize)> = Vec::with_capacity(triangles.len());
    for (input, t) in triangles.iter().enumerate() {
        if !t.iter().flatten().all(|v| v.is_finite()) {
            continue;
        }
        let p = t.map(wide);
        let area = area_of(&p);
        if area <= 1e-9 {
            continue;
        }
        let corner: [u32; 3] = p.map(|c| {
            let k = c.map(|v| (v * 16.0).round() as i64);
            *ids.entry(k).or_insert_with(|| {
                parent.push(parent.len() as u32);
                at.push(c);
                (parent.len() - 1) as u32
            })
        });
        let (a, b) = (root(&mut parent, corner[0]), root(&mut parent, corner[1]));
        parent[b as usize] = a;
        let c = root(&mut parent, corner[2]);
        parent[c as usize] = a;
        kept.push((corner, area, input));
    }
    let mut pieces = crate::fxhash::Map::<u32, Vec<usize>>::default();
    for (n, k) in kept.iter().enumerate() {
        let r = root(&mut parent, k.0[0]);
        pieces.entry(r).or_default().push(n);
    }
    let dist3 = |a: [f64; 3], b: [f64; 3]| {
        let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        dot3(d, d).sqrt()
    };
    let mut of = vec![u32::MAX; triangles.len()];
    let mut out: Vec<Strand> = pieces
        .into_values()
        .enumerate()
        .map(|(piece, tris)| {
            for &n in &tris {
                of[kept[n].2] = piece as u32;
            }
            let area: f64 = tris.iter().map(|&n| kept[n].1).sum();
            // The piece's corners (numbered 0.. here) and its edges.
            let mut local = crate::fxhash::Map::<u32, usize>::default();
            let mut vert: Vec<[f64; 3]> = Vec::new();
            let mut edges: Vec<Vec<(usize, f64)>> = Vec::new();
            for &n in &tris {
                let c = kept[n].0.map(|id| {
                    *local.entry(id).or_insert_with(|| {
                        vert.push(at[id as usize]);
                        edges.push(Vec::new());
                        vert.len() - 1
                    })
                });
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    let l = dist3(vert[c[i]], vert[c[j]]);
                    edges[c[i]].push((c[j], l));
                    edges[c[j]].push((c[i], l));
                }
            }
            // Distances over the surface from `from` (Dijkstra).
            let over = |from: usize| -> Vec<f64> {
                let mut d = vec![f64::INFINITY; vert.len()];
                let mut heap = std::collections::BinaryHeap::new();
                d[from] = 0.0;
                heap.push((std::cmp::Reverse(0u64), from));
                while let Some((std::cmp::Reverse(k), v)) = heap.pop() {
                    let dv = f64::from_bits(k);
                    if dv > d[v] {
                        continue;
                    }
                    for &(w, l) in &edges[v] {
                        let nd = dv + l;
                        if nd < d[w] {
                            d[w] = nd;
                            // Distances are not negative: their bits order as they do.
                            heap.push((std::cmp::Reverse(nd.to_bits()), w));
                        }
                    }
                }
                d
            };
            let furthest = |d: &[f64]| {
                d.iter()
                    .enumerate()
                    .fold((0, -1.0), |b, (i, &x)| if x > b.1 { (i, x) } else { b })
            };
            let start = furthest(&over(0)).0;
            let d = over(start);
            let length = furthest(&d).1.max(0.0);
            let n = ((length / STRAND_STEP).ceil() as usize).clamp(1, STRAND_POINTS - 2);
            let step = |i: usize| ((d[i] / length.max(1e-9) * n as f64) as usize).min(n - 1);
            let mut sum = vec![([0.0f64; 3], 0.0f64); n];
            for (i, p) in vert.iter().enumerate() {
                let s = &mut sum[step(i)];
                for (acc, v) in s.0.iter_mut().zip(p) {
                    *acc += v;
                }
                s.1 += 1.0;
            }
            // The steps' middles in order, and where each step's is among them.
            let mut index = vec![0usize; n];
            let mut inner: Vec<[f64; 3]> = Vec::with_capacity(n);
            for (b, (c, w)) in sum.iter().enumerate() {
                if *w > 0.0 {
                    inner.push(c.map(|v| v / w));
                }
                index[b] = inner.len().saturating_sub(1);
            }
            // The line: the middles, carried on at each end as far as the end step's corners
            // reach past its middle.
            let last = inner.len() - 1;
            let out_from = |end: usize, q: usize| {
                let p = inner[end];
                let w = [p[0] - inner[q][0], p[1] - inner[q][1], p[2] - inner[q][2]];
                let l = dot3(w, w).sqrt();
                if l.is_nan() || l <= 1e-9 {
                    return p;
                }
                let w = w.map(|v| v / l);
                let reach = vert
                    .iter()
                    .enumerate()
                    .filter(|&(k, _)| index[step(k)] == end)
                    .map(|(_, c)| dot3([c[0] - p[0], c[1] - p[1], c[2] - p[2]], w))
                    .fold(0.0, f64::max);
                [
                    p[0] + w[0] * reach,
                    p[1] + w[1] * reach,
                    p[2] + w[2] * reach,
                ]
            };
            let mut line = Vec::with_capacity(inner.len() + 2);
            line.push(if last > 0 { out_from(0, 1) } else { inner[0] });
            line.extend(inner.iter().copied());
            line.push(if last > 0 {
                out_from(last, last - 1)
            } else {
                inner[0]
            });
            // Each corner's distance from the line (the segments on either side of its own
            // step's middle, line[i + 1]).
            let to_segment = |p: [f64; 3], a: [f64; 3], b: [f64; 3]| {
                let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
                let t = (dot3(ap, ab) / dot3(ab, ab).max(1e-12)).clamp(0.0, 1.0);
                let e = [ap[0] - ab[0] * t, ap[1] - ab[1] * t, ap[2] - ab[2] * t];
                dot3(e, e).sqrt()
            };
            let mut across = 0.0;
            for (k, p) in vert.iter().enumerate() {
                let i = index[step(k)];
                across += (i..(i + 2).min(line.len() - 1))
                    .map(|j| to_segment(*p, line[j], line[j + 1]))
                    .fold(f64::INFINITY, f64::min);
            }
            let length: f64 = line.windows(2).map(|w| dist3(w[0], w[1])).sum();
            // Twice the corners' mean distance from the line; at least the area over the length
            // over pi (a round cable's diameter; a coarse piece whose few corners all lie on its
            // own line is not taken for a thin one).
            let width = (2.0 * across / vert.len() as f64)
                .max(area / length.max(1e-9) / std::f64::consts::PI);
            Strand {
                line: line.into_iter().map(|p| p.map(|v| v as f32)).collect(),
                width,
                length,
                area,
                piece: piece as u32,
            }
        })
        .collect();
    // The largest first (the order of a map's values is not stable).
    out.sort_by(|x, y| y.area.total_cmp(&x.area));
    (out, of)
}

/// What the maps keep of a geometry: its object-space bounding sphere, its cables when it is
/// cables ([`thin_shape`]: round cables, or ribbons with the cable in their alpha), and for the
/// dump tool its pieces' count and the largest few's width and length.
#[derive(Clone, Debug)]
pub(crate) struct Body {
    pub bounds: ([f64; 3], f64),
    pub thin: Option<Thin>,
    /// With cables taken out of a geometry that is not all cables: its other triangles (their
    /// numbers in its draw), drawn into the depth maps instead of the whole.
    pub solid: Option<std::sync::Arc<Vec<u32>>>,
    /// ... and those triangles as a list of the device's own ([`List`]), made with the body (so a
    /// body made again for new bytes has its own).
    pub solid_list: Option<List>,
    /// A geometry of ribbons with other pieces in it (round cables, small bits): its ribbons'
    /// triangles, the only ones whose alpha is added into the coverage maps (a round cable there
    /// would be cut into texel-sized dots).
    pub ribbon_tris: Option<std::sync::Arc<Vec<u32>>>,
    /// ... as a list of the device's own.
    pub ribbon_list: Option<List>,
    /// A geometry of round cables and ribbons whose ribbons are no cables after all (opaque, or
    /// a texture too opaque, [`ribbon_texture`]: a strip): its round cables alone ([`Thin`]
    /// without ribbons), and its other triangles (the strips and small bits), drawn into the depth
    /// maps as a caster's ([`Body::solid`] for that case; review of #693).
    pub rounds: Option<Thin>,
    pub strips: Option<std::sync::Arc<Vec<u32>>>,
    /// ... as a list of the device's own.
    pub strips_list: Option<List>,
    pub pieces: usize,
    pub look: Vec<(f32, f32)>,
    /// Its pieces by kind: round cables, ribbons, others (how many, their part of its area).
    pub kinds: [(usize, f32); 3],
    /// Its triangles, kept only for the dump tool (`NV_SUN_SHADOWS_DUMP_DIR`).
    pub triangles: Option<std::sync::Arc<Vec<[[f32; 3]; 3]>>>,
}

/// A list of triangles' corners (indices, 32-bit) in a buffer of the device's own, and how many.
#[derive(Clone)]
pub(crate) struct List {
    pub buf: std::sync::Arc<crate::device::Buf>,
    pub count: u32,
}

impl std::fmt::Debug for List {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "List({})", self.count)
    }
}

impl Body {
    /// A body of bounds alone (a skinned caster: its sphere is worked out each frame from its
    /// bones, [`skin_bounds`]; no pieces, no cables).
    pub fn bare(bounds: ([f64; 3], f64)) -> Body {
        Body {
            bounds,
            thin: None,
            solid: None,
            solid_list: None,
            ribbon_tris: None,
            ribbon_list: None,
            rounds: None,
            strips: None,
            strips_list: None,
            pieces: 0,
            look: Vec::new(),
            kinds: [(0, 0.0); 3],
            triangles: None,
        }
    }

    /// A geometry's body from its triangles (object-space corners); none without any. Not split
    /// into pieces unless `split` (a geometry the game keeps writing is drawn whole: its pieces
    /// would be worked out again every frame).
    pub fn of(triangles: &[[[f32; 3]; 3]], split: bool) -> Option<Body> {
        let bounds = bounds(triangles.iter().flatten().copied())?;
        let whole = || Body {
            bounds,
            thin: None,
            solid: None,
            solid_list: None,
            ribbon_tris: None,
            ribbon_list: None,
            rounds: None,
            strips: None,
            strips_list: None,
            pieces: 0,
            look: Vec::new(),
            kinds: [(0, 0.0); 3],
            triangles: dump_dir().map(|_| std::sync::Arc::new(triangles.to_vec())),
        };
        if !split {
            return Some(whole());
        }
        // Cheap first: a geometry whose area over its longest side is wider than many cables side
        // by side (a wall, a rock, a house) is not split into pieces.
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        let mut area = 0.0;
        for t in triangles {
            let p = t.map(wide);
            for c in &p {
                for k in 0..3 {
                    lo[k] = lo[k].min(c[k]);
                    hi[k] = hi[k].max(c[k]);
                }
            }
            let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
            let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
            let n = cross(e1, e2);
            area += 0.5 * dot3(n, n).sqrt();
        }
        let long = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
        let girth = area / long.max(1e-6);
        if girth.is_nan() || girth >= MANY_CABLES * THIN_WIDTH * std::f64::consts::PI {
            return Some(whole());
        }
        let (s, of) = pieces(triangles);
        let look = s
            .iter()
            .take(4)
            .map(|p| (p.width as f32, p.length as f32))
            .collect();
        let pieces = s.len();
        let total: f64 = s.iter().map(|p| p.area).sum::<f64>().max(1e-12);
        let mut kinds = [(0usize, 0.0f32); 3];
        for p in &s {
            let k = if p.thin() {
                0
            } else if p.ribbon() {
                1
            } else {
                2
            };
            kinds[k].0 += 1;
            kinds[k].1 += (p.area / total) as f32;
        }
        // All cables (and small bits): drawn as cables. Else its round cables are taken out of it:
        // drawn as cables, the rest as before (a telegraph line's poles and crossbars with its wires
        // in one geometry, as Goodsprings' is).
        // The triangles (their numbers in the draw) of the pieces `keep` takes (degenerate ones,
        // in no piece, left out: they draw nothing).
        let of_pieces = |keep: &dyn Fn(u32) -> bool| -> Vec<u32> {
            (0..triangles.len() as u32)
                .filter(|&t| {
                    let p = of[t as usize];
                    p != u32::MAX && keep(p)
                })
                .collect()
        };
        // Round cables beside ribbons: the round ones alone and the rest, for when the ribbons
        // turn out to be strips (decided by the draw's texture, [`ribbon_texture`]).
        let found = thin_of(s.clone());
        let (rounds, strips) = match &found {
            Some(t) if t.ribbons && t.rounds => {
                let cables: Vec<Strand> = t.strands.iter().filter(|p| p.thin()).cloned().collect();
                let out: crate::fxhash::Set<u32> = cables.iter().map(|c| c.piece).collect();
                (
                    Some(Thin {
                        strands: std::sync::Arc::new(cables),
                        ribbons: false,
                        rounds: true,
                    }),
                    Some(std::sync::Arc::new(of_pieces(&|p| !out.contains(&p)))),
                )
            }
            _ => (None, None),
        };
        let (thin, solid, ribbon_tris) = match found {
            Some(t) => {
                // A geometry of ribbons with anything else in it: only the ribbons' alpha is
                // added into the coverage maps.
                let ribbon_tris = if t.ribbons && (t.rounds || t.strands.len() < s.len()) {
                    let ribbons: crate::fxhash::Set<u32> = t
                        .strands
                        .iter()
                        .filter(|p| !p.thin())
                        .map(|p| p.piece)
                        .collect();
                    Some(std::sync::Arc::new(of_pieces(&|p| ribbons.contains(&p))))
                } else {
                    None
                };
                (Some(t), None, ribbon_tris)
            }
            None => {
                let cables: Vec<Strand> = s.iter().filter(|p| p.thin()).cloned().collect();
                if cables.is_empty() {
                    (None, None, None)
                } else {
                    let out: crate::fxhash::Set<u32> = cables.iter().map(|c| c.piece).collect();
                    let rest = of_pieces(&|p| !out.contains(&p));
                    (
                        Some(Thin {
                            strands: std::sync::Arc::new(cables),
                            ribbons: false,
                            rounds: true,
                        }),
                        Some(std::sync::Arc::new(rest)),
                        None,
                    )
                }
            }
        };
        Some(Body {
            bounds,
            thin,
            solid,
            solid_list: None,
            ribbon_tris,
            ribbon_list: None,
            rounds,
            strips,
            strips_list: None,
            pieces,
            look,
            kinds,
            triangles: dump_dir().map(|_| std::sync::Arc::new(triangles.to_vec())),
        })
    }
}

/// `NV_SUN_SHADOWS_DUMP_DIR` (a tool, with `NV_SUN_SHADOWS_DUMP`): where the dump writes each near
/// caster's triangles (object space, an OBJ file) for study; read once.
pub fn dump_dir() -> Option<&'static str> {
    static DIR: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| std::env::var("NV_SUN_SHADOWS_DUMP_DIR").ok())
        .as_deref()
}

/// A geometry of cables: the strands of its cables (round ones, [`Strand::thin`], or ribbons,
/// [`Strand::ribbon`]), whether any is a ribbon and whether any is round. Each strand is drawn as
/// what it is ([`thin_quads`]): a round one at its width, a ribbon by its texture's alpha.
#[derive(Clone, Debug, PartialEq)]
pub struct Thin {
    pub strands: std::sync::Arc<Vec<Strand>>,
    pub ribbons: bool,
    pub rounds: bool,
}

/// The cables of a geometry's pieces ([`strands`]): none unless every piece is a cable or a ribbon
/// but small bits of at most [`BITS`] of its area (a pole with its wires is drawn as it always
/// was).
pub fn thin_of(pieces: Vec<Strand>) -> Option<Thin> {
    let total: f64 = pieces.iter().map(|s| s.area).sum();
    let (lines, bits): (Vec<Strand>, Vec<Strand>) =
        pieces.into_iter().partition(|s| s.thin() || s.ribbon());
    let bits: f64 = bits.iter().map(|s| s.area).sum();
    if lines.is_empty() || bits.is_nan() || bits > BITS * total {
        return None;
    }
    let ribbons = lines.iter().any(|s| !s.thin());
    let rounds = lines.iter().any(|s| s.thin());
    Some(Thin {
        strands: std::sync::Arc::new(lines),
        ribbons,
        rounds,
    })
}

/// [`thin_of`] a geometry's triangles.
pub fn thin_shape(triangles: &[[[f32; 3]; 3]]) -> Option<Thin> {
    thin_of(strands(triangles))
}

/// Whether a sphere in the camera's view space (`centre`, `radius`) lies wholly inside the
/// camera's view (`frustum` left, right, bottom, top at unit distance) between depths `near` and
/// `far`: the game draws such an object every frame it is there (unless its own distance fade
/// hides it), so one it did not draw is gone.
pub fn wholly_in_view(
    frustum: [f32; 4],
    centre: [f64; 3],
    radius: f64,
    near: f64,
    far: f64,
) -> bool {
    let [l, r, b, t] = frustum.map(f64::from);
    let [x, y, z] = centre;
    let inside = |n: [f64; 3]| {
        let len = dot3(n, n).sqrt();
        dot3(n, [x, y, z]) / len >= radius
    };
    z - radius >= near
        && z + radius <= far
        && inside([1.0, 0.0, -l])
        && inside([-1.0, 0.0, r])
        && inside([0.0, 1.0, -b])
        && inside([0.0, -1.0, t])
}

/// Report 012 (a distant-object LOD block's segment kept casting where the game draws the cell
/// itself): whether a kept caster the game has not drawn for more than [`GRACE`] frames, at
/// `centre` and `radius` in the camera's view space, is gone although part of it may be out of
/// sight: the game drew other ranges of its buffers this frame (`others_drawn`: its block, the
/// segments it still shows, [`RangesDrawn::others`]) and its sphere reaches into the view up to
/// the view's own far plane `far`, or the camera stands inside it (a segment the game turned off
/// for a loaded cell, which is never wholly in view from there). The game culls a block's pieces
/// one by one against the view, so a piece whose sphere reaches into it and that is not drawn was
/// turned off, not culled (review of #844: its centre may be out of the view, the cell beside the
/// player's, or deeper than the cascades reach).
pub fn segment_gone(
    frustum: [f32; 4],
    centre: [f64; 3],
    radius: f64,
    near: f64,
    far: f64,
    others_drawn: bool,
) -> bool {
    let inside = dot3(centre, centre).sqrt() < radius;
    others_drawn && (inside || partly_in_view(frustum, centre, radius, near, far))
}

/// The sun direction one cascade's map was drawn for: kept until the sun has turned far enough
/// from it to move a shadow edge in that map by half a texel ([`turn_limit`]); then the map is
/// drawn again with the sun as it is ([`sun_turns`] picks which maps take it in a frame).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SunKeep {
    pub kept: Option<[f64; 3]>,
}

impl SunKeep {
    /// How far (radians) the sun has turned from the direction kept; none before the first.
    pub fn turn(&self, to_sun: [f32; 3]) -> Option<f64> {
        let now = normalize(wide(to_sun));
        self.kept.map(|k| dot3(k, now).clamp(-1.0, 1.0).acos())
    }

    /// Keeps the sun as it is now.
    pub fn take(&mut self, to_sun: [f32; 3]) {
        self.kept = Some(normalize(wide(to_sun)));
    }

    /// The direction kept, or the sun as it is now before the first.
    pub fn direction(&self, to_sun: [f32; 3]) -> [f64; 3] {
        self.kept.unwrap_or_else(|| normalize(wide(to_sun)))
    }
}

/// How high (game units, measured along the sun's rays) a caster stands over the ground its
/// shadow falls on, for the turn rule: a telegraph pole, a tall house.
pub const SHADOW_REACH: f64 = 1500.0;
/// The sun this low (the sine of its height over the horizon) and lower counts as this low for the
/// turn rule.
pub const TURN_MIN_SUN_SINE: f64 = 0.17;
/// A map whose sun is this many times past its limit takes the sun in the same frame as the others
/// that are (time running fast: a wait, a sleep, a set hour); below it, one map a frame.
pub const OVERDUE: f64 = 4.0;

/// The sun's turn (radians) that moves a shadow edge by half a texel of a map whose texel is
/// `texel` (game units), for a caster [`SHADOW_REACH`] over the ground with the sun's height's sine
/// `sine`: the edge's end moves by reach x turn / sine^2 (a low sun's long shadows move fastest).
pub fn turn_limit(texel: f64, sine: f64) -> f64 {
    turn_limit_at(texel, sine, SHADOW_REACH)
}

/// [`turn_limit`] for casters `reach` tall (the far map's: [`FAR_REACH`]).
pub fn turn_limit_at(texel: f64, sine: f64, reach: f64) -> f64 {
    let s = sine.clamp(TURN_MIN_SUN_SINE, 1.0);
    0.5 * texel * s * s / reach
}

/// Which maps take the sun as it is now, from each one's turn as a part of its limit (`over`:
/// infinite for a map never drawn): every map never drawn, and every map [`OVERDUE`]; else the one
/// furthest past its limit (at least 1), so a map is drawn again at most once a frame for the sun
/// and the shadows glide in steps of under half a texel.
pub fn sun_turns(over: [f64; CASCADES]) -> [bool; CASCADES] {
    let mut take = over.map(|o| o >= OVERDUE);
    if !take.iter().any(|&t| t) {
        let (k, most) = over
            .iter()
            .enumerate()
            .fold((0, 0.0f64), |b, (k, &o)| if o > b.1 { (k, o) } else { b });
        if most >= 1.0 {
            take[k] = true;
        }
    }
    take
}

/// Whether a map drawn for `drawn` (none: never drawn) is good for `now`: the same size, step,
/// anchor and snapped centre with the same sun.
pub fn still_good(drawn: Option<&Cascade>, now: &Cascade, sun_changed: bool) -> bool {
    match drawn {
        Some(d) => {
            !sun_changed
                && d.origin == now.origin
                && d.anchor.map(f64::to_bits) == now.anchor.map(f64::to_bits)
                && d.size == now.size
                && d.step.to_bits() == now.step.to_bits()
        }
        None => false,
    }
}

/// A caster's draw without its pipeline ([`GeoKey::drawn`]): its buffers and offsets, its index buffer,
/// its range and base vertex.
pub(crate) type Drawn = ([(u64, u64); 8], u64, u32, u32, i32);

/// What a caster draws: its pipeline, buffers (by their own numbers, [`crate::device::Buf::id`],
/// offset and upload count) and range. One geometry can stand in several places ([`Cache`]).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct GeoKey {
    pub pipe: u32,
    pub streams: [(u64, u64, u64); 8],
    pub index: (u64, u64),
    pub start: u32,
    pub count: u32,
    pub base_vertex: i32,
}

impl GeoKey {
    /// The same geometry whatever has been written into its buffers since (their upload counts
    /// left out): what a caster whose buffers the game writes every frame keeps from one frame to
    /// the next.
    pub fn geometry(&self) -> GeoKey {
        GeoKey {
            streams: self.streams.map(|(b, o, _)| (b, o, 0)),
            index: (self.index.0, 0),
            ..self.clone()
        }
    }

    /// The draw whatever its pipeline and whatever has been written into its buffers since: what a
    /// caster whose kind changes keeps while its new pipeline is on its way.
    pub fn drawn(&self) -> Drawn {
        (
            self.streams.map(|(b, o, _)| (b, o)),
            self.index.0,
            self.start,
            self.count,
            self.base_vertex,
        )
    }

    /// Its buffers alone (their own numbers, without offsets' upload counts, ranges or pipeline):
    /// what an LOD block's segments share, each segment a range of the same buffers.
    pub fn buffers(&self) -> ([u64; 8], u64) {
        (self.streams.map(|(b, _, _)| b), self.index.0)
    }
}

/// The ranges the game drew this frame from each pair of buffers ([`GeoKey::buffers`]): whether a
/// kept caster's buffers had a DIFFERENT range of them drawn (an LOD block's other pieces), not only
/// another copy of the same range at another place (a mesh shared by two objects: review of #844).
#[derive(Default)]
pub(crate) struct RangesDrawn(crate::fxhash::Map<([u64; 8], u64), Vec<Range>>);

/// A range of a geometry's buffers: its first index, triangle count and base vertex.
type Range = (u32, u32, i32);

impl RangesDrawn {
    pub fn insert(&mut self, k: &GeoKey) {
        let range = (k.start, k.count, k.base_vertex);
        let ranges = self.0.entry(k.buffers()).or_default();
        if !ranges.contains(&range) {
            ranges.push(range);
        }
    }

    /// Whether a range of `k`'s buffers other than its own was drawn.
    pub fn others(&self, k: &GeoKey) -> bool {
        let range = (k.start, k.count, k.base_vertex);
        self.0
            .get(&k.buffers())
            .is_some_and(|r| r.iter().any(|x| *x != range))
    }
}

/// What drawing a caster again takes.
#[derive(Clone)]
pub(crate) struct Draw {
    /// Its depth-only pipeline ([`Gpu::pipelines`]).
    pub pipe: u32,
    pub streams: [Option<(std::sync::Arc<crate::device::Buf>, u64, u64)>; 8],
    /// The index buffer and its upload count when drawn ([`crate::device::Buf::uploads`]).
    pub index: Option<(std::sync::Arc<crate::device::Buf>, u64)>,
    /// The game's index buffer and its upload count when `index` is the device's own (a geometry
    /// with its cables taken out, [`Body::solid`]): watched for writes as `index` is.
    pub watch: Option<(std::sync::Arc<crate::device::Buf>, u64)>,
    /// Cables taken out of it ([`Body::solid`]): its draw is the rest, drawn into the depth maps as
    /// any caster while its cables are drawn into the coverage maps.
    pub rest: bool,
    pub start: u32,
    pub count: u32,
    pub base_vertex: i32,
    /// Its vertex shader's float constants as drawn and `ModelViewProj`'s first register.
    pub consts: Box<[u8]>,
    pub mvp: u32,
    /// Its vertex block's header (in the device's list of them).
    pub header: u32,
    /// An alpha-tested caster's cut-out ([`Cutout`]): drawn through its own pixel shader.
    pub cutout: Option<Cutout>,
    /// A cable's strands ([`thin_shape`]): drawn into the thin casters' coverage maps, not the
    /// depth maps.
    pub thin: Option<Thin>,
    /// A ribbon cable's (a cut-out of [`Thin::ribbons`]) coverage draw ([`Ribbon`]).
    pub ribbon: Option<Ribbon>,
}

/// How a ribbon cable's alpha is added into the coverage maps: its pipeline ([`Gpu::make_pipeline`]
/// with a target), its pixel block's header (no alpha test, the textures read at their own level),
/// and, for a geometry with other pieces than ribbons, a list of its ribbons' triangles alone
/// ([`Body::ribbon_list`], a list pipeline) drawn with this base vertex.
#[derive(Clone)]
pub(crate) struct Ribbon {
    pub pipe: u32,
    pub header: u32,
    pub list: Option<(List, i32)>,
}

/// What an alpha-tested caster draws its cut-out with: its pixel shader's textures (bind group 1),
/// the vertex shader's (none: an empty group 2), its pixel block's header with the alpha test as
/// the game set it (never alpha to coverage: the map has one sample) and its float constants.
#[derive(Clone)]
pub(crate) struct Cutout {
    pub textures: wgpu::BindGroup,
    pub empty: wgpu::BindGroup,
    pub header: u32,
    pub consts: Box<[u8]>,
}

impl Draw {
    /// Whether a buffer of the game's it draws from was written since, or let go by the game (released,
    /// [`crate::device::Buf::released`], however many places hold it; or only this draw holds it). The device's own list of a geometry without its cables (`index` when
    /// [`Draw::rest`]) is no buffer of the game's: this draw may well hold it alone (the device's
    /// bodies forgotten, review of #693); the game's index buffer is `watch` then.
    pub fn stale(&self) -> bool {
        let gone = |b: &std::sync::Arc<crate::device::Buf>, n: u64| {
            std::sync::Arc::strong_count(b) == 1
                || b.released.load(Ordering::Relaxed)
                || b.uploads.load(Ordering::Relaxed) != n
        };
        self.streams.iter().flatten().any(|(b, _, n)| gone(b, *n))
            || (!self.rest && self.index.as_ref().is_some_and(|(b, n)| gone(b, *n)))
            || self.watch.as_ref().is_some_and(|(b, n)| gone(b, *n))
    }

    /// Its `ModelViewProj` as drawn.
    pub fn mvp(&self) -> [[f32; 4]; 4] {
        std::array::from_fn(|r| {
            std::array::from_fn(|j| {
                let o = 16 * (self.mvp as usize + r) + 4 * j;
                f32::from_le_bytes(self.consts[o..o + 4].try_into().expect("4 bytes"))
            })
        })
    }
}

/// An opaque world draw of this frame on the scene, for the sun's maps.
pub(crate) struct Caster {
    pub key: GeoKey,
    /// A character's skinned draw ([`Skin`]): cast this frame as posed, never kept.
    pub skinned: bool,
    /// Its object-space bounding sphere.
    pub bounds: ([f64; 3], f64),
    /// Its pieces ([`Body`]; shared with the device's cache of bodies, not copied a draw).
    pub body: std::sync::Arc<Body>,
    pub draw: Draw,
    /// Its first texture's mean alpha ([`ribbon_texture`]; not a number: none or not known), for
    /// the dump tool.
    pub alpha: f32,
    /// The depth surface it was drawn on.
    pub depth: u64,
}

/// One place of a geometry in the world, with the frame it was last drawn in and the frame it came.
pub struct Instance<T> {
    pub world: World,
    pub centre: [f64; 3],
    pub radius: f64,
    pub seen: u64,
    pub born: u64,
    /// It moves: drawn each frame over a copy of the still maps, not into them
    /// ([`Cache::mark_moves`]); let go as soon as a frame does not draw it.
    pub moving: bool,
    /// Its geometry moved on from here (this place was paired with a new one): let go at the sweep.
    pub left: bool,
    pub payload: T,
}

impl<T> Instance<T> {
    /// Whether, not drawn in frame `now`, it is gone because it moved: a moving place, or one a
    /// new place of its geometry was paired with.
    pub fn moved_on(&self, now: u64) -> bool {
        self.seen != now && (self.moving || self.left)
    }
}

/// How far a moving caster's centre may go between two frames and still be the same object
/// moved (about 3.7 m: faster than anything the game moves that casts).
pub const MOVE_REACH: f64 = 256.0;

/// The frames a moving place stands still before it is still again ([`Cache::settle`]).
pub const SETTLE: u64 = 30;

/// Whether a sphere in the camera's view space (`centre`, `radius`) reaches into the camera's view
/// (`frustum` left, right, bottom, top at unit distance) between depths `near` and `far`.
pub fn partly_in_view(
    frustum: [f32; 4],
    centre: [f64; 3],
    radius: f64,
    near: f64,
    far: f64,
) -> bool {
    let [l, r, b, t] = frustum.map(f64::from);
    let inside = |n: [f64; 3]| dot3(n, centre) / dot3(n, n).sqrt() >= -radius;
    centre[2] + radius >= near
        && centre[2] - radius <= far
        && inside([1.0, 0.0, -l])
        && inside([-1.0, 0.0, r])
        && inside([0.0, 1.0, -b])
        && inside([0.0, -1.0, t])
}

/// The pairing rule of [`Cache::mark_moves`] for a camera at `position` with `axes` (right, up,
/// ahead) and `frustum`, `near`, `far`: a new place is an old one moved when the two centres are
/// within [`MOVE_REACH`] and the old place still reaches into the view (a copy that left the view
/// was not drawn because it is out of sight, not because it moved: a fence post leaving at one
/// edge as another enters is no move), or, out of the view (the camera turned, or the object
/// moved out past the edge), when the new centre lies inside the old place's own sphere (no two
/// copies of a geometry stand that close).
pub fn mover<T>(
    frustum: [f32; 4],
    position: [f64; 3],
    axes: [[f64; 3]; 3],
    near: f64,
    far: f64,
) -> impl Fn(&Instance<T>, &Instance<T>) -> bool {
    move |old, new| {
        let d: [f64; 3] = std::array::from_fn(|k| old.centre[k] - position[k]);
        let v = [dot3(axes[0], d), dot3(axes[1], d), dot3(axes[2], d)];
        let m: [f64; 3] = std::array::from_fn(|k| new.centre[k] - old.centre[k]);
        let apart = dot3(m, m).sqrt();
        apart <= MOVE_REACH
            && (partly_in_view(frustum, v, old.radius, near, far) || apart <= old.radius)
    }
}

/// The casters around the camera across frames: what the game drew, kept while it can still
/// cast (the maps are drawn from it, so objects out of sight behind the camera still cast, and a
/// map is drawn again only when something in it came, went or moved).
pub struct Cache<K, T> {
    /// (The fast hasher: the keys are the device's own buffers and ranges, and hashing every kept
    /// caster's key each frame with the default one cost most of a millisecond standing still.)
    map: crate::fxhash::Map<K, Vec<Instance<T>>>,
    len: usize,
}

impl<K: std::hash::Hash + Eq, T> Default for Cache<K, T> {
    fn default() -> Self {
        Cache {
            map: crate::fxhash::Map::default(),
            len: 0,
        }
    }
}

impl<K: std::hash::Hash + Eq + Clone, T> Cache<K, T> {
    /// A caster drawn in frame `now` at `world` (object-space bounds `local`): kept when the same
    /// geometry is at the same place, else added (moving from the start when `moving`: a geometry
    /// whose buffers the game writes); the world sphere of one added.
    pub fn see(
        &mut self,
        key: K,
        world: World,
        local: ([f64; 3], f64),
        now: u64,
        moving: bool,
        payload: impl FnOnce() -> T,
    ) -> Option<([f64; 3], f64)> {
        self.see_within(key, world, local, now, moving, 0.05, payload)
    }

    /// [`Cache::see`] with places the same within `slack` game units ([`same_place_within`]).
    #[allow(clippy::too_many_arguments)]
    pub fn see_within(
        &mut self,
        key: K,
        world: World,
        local: ([f64; 3], f64),
        now: u64,
        moving: bool,
        slack: f64,
        payload: impl FnOnce() -> T,
    ) -> Option<([f64; 3], f64)> {
        let places = self.map.entry(key).or_default();
        if let Some(i) = places
            .iter_mut()
            .find(|i| same_place_within(&i.world, &world, slack))
        {
            i.seen = now;
            return None;
        }
        let centre = place_point(&world, local.0);
        let radius = local.1 * stretch(&world);
        places.push(Instance {
            world,
            centre,
            radius,
            seen: now,
            born: now,
            moving,
            left: false,
            payload: payload(),
        });
        self.len += 1;
        Some((centre, radius))
    }

    /// Motion, decided place by place (never for a whole geometry: fence posts, poles and rocks
    /// are many places of one geometry). For each geometry in `came` (places added in frame
    /// `now`), its new places are paired with its places drawn the frame before and not in this
    /// one, one for one, the nearest pairs first, wherever `pair(old, new)` holds ([`mover`]);
    /// other copies of the geometry coming or going in the same frame (a second can, a fence post
    /// leaving the view) change nothing for a real move. A paired new place moves; its old place
    /// has left (the sweep lets it go). At most `room` places are marked; returns how many were.
    pub fn mark_moves<'a>(
        &mut self,
        now: u64,
        came: impl IntoIterator<Item = &'a K>,
        room: usize,
        pair: impl Fn(&Instance<T>, &Instance<T>) -> bool,
    ) -> usize
    where
        K: 'a,
    {
        let mut marked = 0;
        for key in came {
            let Some(places) = self.map.get_mut(key) else {
                continue;
            };
            let new: Vec<usize> = (0..places.len())
                .filter(|&n| places[n].born == now && places[n].seen == now)
                .collect();
            let old: Vec<usize> = (0..places.len())
                .filter(|&o| places[o].seen + 1 == now && !places[o].left)
                .collect();
            let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
            for &n in &new {
                for &o in &old {
                    if pair(&places[o], &places[n]) {
                        let d: [f64; 3] =
                            std::array::from_fn(|k| places[o].centre[k] - places[n].centre[k]);
                        pairs.push((dot3(d, d), n, o));
                    }
                }
            }
            pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut taken = vec![false; places.len()];
            for (_, n, o) in pairs {
                if taken[n] || taken[o] {
                    continue;
                }
                taken[n] = true;
                taken[o] = true;
                if marked >= room {
                    return marked;
                }
                places[n].moving = true;
                places[o].left = true;
                marked += 1;
            }
        }
        marked
    }

    /// Moving places that have stood still: one drawn in frame `now` at the place it came to
    /// `frames` or more frames before stops moving (it casts from the still maps again, also from
    /// out of sight); the world spheres of those, for the still maps to be drawn again.
    pub fn settle(&mut self, now: u64, frames: u64) -> Vec<([f64; 3], f64)> {
        let mut out = Vec::new();
        for i in self.map.values_mut().flatten() {
            if i.moving && i.seen == now && now - i.born >= frames {
                i.moving = false;
                out.push((i.centre, i.radius));
            }
        }
        out
    }

    /// Lets go of the casters `gone` says are gone (it is asked of every one); the geometry, world
    /// sphere and whether it was moving (then it was in no still map) of each one let go.
    #[allow(clippy::type_complexity)]
    pub fn sweep(
        &mut self,
        mut gone: impl FnMut(&K, &Instance<T>) -> bool,
    ) -> Vec<(K, ([f64; 3], f64), bool)> {
        let mut out = Vec::new();
        self.map.retain(|k, places| {
            places.retain(|i| {
                let g = gone(k, i);
                if g {
                    out.push((k.clone(), (i.centre, i.radius), i.moving));
                }
                !g
            });
            !places.is_empty()
        });
        self.len -= out.len();
        out
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether any place of geometry `key` is kept.
    pub fn contains(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = &Instance<T>> {
        self.map.values().flatten()
    }

    /// Each place with its geometry.
    pub fn iter_keyed(&self) -> impl Iterator<Item = (&K, &Instance<T>)> {
        self.map
            .iter()
            .flat_map(|(k, places)| places.iter().map(move |i| (k, i)))
    }
}

/// A character of this frame, posed (a skinned caster): its draw, the place of the space its bones
/// put it in, and its world sphere.
pub(crate) type Skinned = (Draw, World, [f64; 3], f64);

/// The light list of a frame.
#[derive(Default)]
pub(crate) struct Lists {
    pub casters: Vec<Caster>,
}

impl Lists {
    pub fn clear(&mut self) {
        self.casters.clear();
    }
}

/// Where sample 0 of a pixel lies, from the pixel's centre, in Vulkan's and Direct3D's standard
/// sample patterns: the debug step reads a multisampled depth's sample 0, so it places the point
/// there.
pub fn sample0_offset(samples: u32) -> [f32; 2] {
    match samples {
        2 => [0.25, 0.25],
        4 => [-0.125, -0.375],
        8 => [0.0625, -0.1875],
        16 => [0.0625, 0.0625],
        _ => [0.0, 0.0],
    }
}

/// The lookup's uniform block, in bytes ([`lookup_uniforms`]).
pub const LOOKUP_SIZE: u64 = 8 * 16 + 4 * CASCADES as u64 * 16 + 8 * 16;

/// The thin casters' coverage maps: texels a side (a layer a cascade, over the same square as the
/// cascade's depth map, so a texel is `SIZE / THIN_SIZE` of its texels).
pub const THIN_SIZE: u32 = 1024;
/// Their format: how many strands were drawn over a texel (added), the sum of their depths (less
/// the middle of the depth range, where half floats are finest; added), the sum of the bands they
/// were drawn over (game units; added), and their coverage (the most drawn over it: wires of a
/// line closer than a texel cast as one, not as their sum, which merged a telegraph line's wires
/// into heavy bands; a ribbon drawn on both sides is one cable).
pub const THIN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The sun's width across the sky (radians: half a degree): a strand `d` units over a receiver
/// casts a soft band about `SUN_WIDTH x d` wide.
pub const SUN_WIDTH: f32 = 0.0093;
/// A strand is drawn at least this many of its map's texels wide (so it covers a texel centre all
/// along its length, whatever its slant: no broken line), with its coverage spread over that
/// width.
pub const THIN_DRAWN: f64 = 2.0;
/// A receiver nearer than this (game units, along the sun's rays) to the strand over it takes none
/// of its shadow (the cable itself, the pole top it hangs from), and twice as far takes it whole.
pub const THIN_NEAR: f32 = 12.0;

/// `NV_SUN_SHADOWS_CHARACTERS_ALTERNATE=1` (diagnostic captures only, not a player setting): the
/// characters cast on even frames only, so two frames in a row of one run show the same place with
/// and without them (and their frame times can be told apart); read once.
pub fn characters_alternate() -> bool {
    static ALT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ALT.get_or_init(|| {
        std::env::var("NV_SUN_SHADOWS_CHARACTERS_ALTERNATE").is_ok_and(|v| v.trim() == "1")
    })
}

/// How the thin casters ([`Body::thin`]) are drawn: into their coverage maps (1, the default), or
/// as `NV_SUN_SHADOWS_THIN=solid` asks (captures only, to compare): into the depth maps as any
/// other caster (0); read once.
pub fn thin_maps() -> bool {
    static THIN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THIN.get_or_init(|| std::env::var("NV_SUN_SHADOWS_THIN").map_or(true, |v| v.trim() != "solid"))
}

/// The quads that draw a placed cable's strands into map `c`'s coverage layer (six corners a
/// segment: clip x, y; depth less the middle; coverage; the band the coverage is spread over):
/// each segment `max(width, THIN_DRAWN texels)` wide with its coverage `width / drawn`, so a strand
/// thinner than a texel covers its real share and never draws a broken line. A ribbon's
/// ([`Strand::ribbon`]: its cable is in its cut-out texture's alpha, which its own pipeline adds)
/// quads carry its depth alone, over the ribbon's width, its coverage spread over [`THIN_DRAWN`]
/// texels; drawn only where its alpha is (`alpha`: in the first [`CUTOUT_CASCADES`], which are all of
/// them: ribbon cables cast as far as the cascades reach, as round ones).
pub fn thin_quads(
    c: &Cascade,
    w: &World,
    strands: &[Strand],
    alpha: bool,
    out: &mut Vec<[f32; 5]>,
) {
    let m = c.world_to_light(w);
    let scale = stretch(w);
    let texel = c.half * 2.0 / f64::from(THIN_SIZE);
    for s in strands {
        let ribbon = !s.thin();
        if ribbon && !alpha {
            continue;
        }
        let width = s.width * scale;
        let drawn = width.max(THIN_DRAWN * texel);
        let (cover, band) = if ribbon {
            (0.0, THIN_DRAWN * texel)
        } else {
            ((width / drawn) as f32, drawn)
        };
        let at = |p: [f32; 3]| -> [f64; 3] {
            std::array::from_fn(|r| {
                f64::from(m[r][0]) * f64::from(p[0])
                    + f64::from(m[r][1]) * f64::from(p[1])
                    + f64::from(m[r][2]) * f64::from(p[2])
                    + f64::from(m[r][3])
            })
        };
        // Half the width drawn, in clip units (the map's square is 2 across).
        let half = drawn / c.half / 2.0;
        for seg in s.line.windows(2) {
            let (a, b) = (at(seg[0]), at(seg[1]));
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
            // A segment along the rays (seen end on) covers a spot: drawn square.
            let (px, py) = if len > 1e-9 {
                (-d[1] / len * half, d[0] / len * half)
            } else {
                (half, 0.0)
            };
            let (ex, ey) = if len > 1e-9 { (0.0, 0.0) } else { (0.0, half) };
            let corner = |p: [f64; 3], s: f64, e: f64| {
                [
                    (p[0] + px * s + ex * e) as f32,
                    (p[1] + py * s + ey * e) as f32,
                    (p[2] - 0.5) as f32,
                    cover,
                    band as f32,
                ]
            };
            let (a0, a1) = (corner(a, -1.0, -1.0), corner(a, 1.0, -1.0));
            let (b0, b1) = (corner(b, -1.0, 1.0), corner(b, 1.0, 1.0));
            out.extend([a0, a1, b0, a1, b1, b0]);
        }
    }
}

/// The lookup's uniform block (`SL` in [`LOOKUP_FNS`]), the same for the lighting's variants and
/// the debug step: frustum (left, right, bottom, top), depth (near, far, width, height of the
/// scene), sun (toward it in view space; w 1 when there is a sun this frame), splits (each
/// cascade's far view depth), texels (each cascade's texel in game units), extra (sample 0's place
/// in the pixel ([`sample0_offset`]), where the fade to lit starts, the blend band as a part of a
/// cascade's depth), misc (the debug step's darkness), thin (each cascade's coverage-map texel in
/// game units, 0 when no thin caster is in it: `thin`), then each cascade's matrix from this
/// frame's view space to the map it was drawn as (`drawn`: a map kept from an earlier frame keeps
/// its own place), row by row; then the far map's rows x, y and depth from this frame's view space and
/// its texel (0, the far map unused: `far` none, never drawn).
/// Then the far map before (`far_old`: a redraw just finished) and how far it is blended into the new
/// one (1: the new alone).
#[allow(clippy::too_many_arguments)]
pub fn lookup_uniforms(
    view: &scene_light::Params,
    strength: f32,
    cascades: &[Cascade; CASCADES],
    drawn: &[Cascade; CASCADES],
    thin: [bool; CASCADES],
    far: Option<&Cascade>,
    far_old: Option<(&Cascade, f32)>,
    chars: u32,
    chars_allow: f32,
    axes: [[f64; 3]; 3],
    position: [f64; 3],
    samples: u32,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let last = cascades[CASCADES - 1].far;
    let sample0 = sample0_offset(samples);
    let on = if strength > 0.0 { 1.0 } else { 0.0 };
    let mut f = vec![
        view.left,
        view.right,
        view.bottom,
        view.top,
        view.near,
        view.far,
        width as f32,
        height as f32,
        view.sun[0],
        view.sun[1],
        view.sun[2],
        on,
    ];
    f.extend(cascades.iter().map(|c| c.far));
    f.extend(drawn.iter().map(|c| c.texel as f32));
    f.extend([sample0[0], sample0[1], last * (1.0 - FADE), BLEND]);
    f.extend([
        DARKNESS * (strength / scene_light::SHADOW_STRENGTH).clamp(0.0, 1.0),
        if grey_view() { 1.0 } else { 0.0 },
        chars as f32,
        chars_allow,
    ]);
    f.extend((0..CASCADES).map(|k| {
        if thin[k] {
            (drawn[k].half * 2.0 / f64::from(THIN_SIZE)) as f32
        } else {
            0.0
        }
    }));
    for c in drawn {
        for row in &c.view_to_light_for(axes, position) {
            f.extend(row.iter().map(|&v| v as f32));
        }
    }
    match far {
        Some(c) => {
            for row in &c.view_to_light_for(axes, position)[..3] {
                f.extend(row.iter().map(|&v| v as f32));
            }
            f.extend([c.texel as f32, 0.0, 0.0, 0.0]);
        }
        None => f.extend([0.0; 16]),
    }
    match far_old {
        Some((c, t)) => {
            for row in &c.view_to_light_for(axes, position)[..3] {
                f.extend(row.iter().map(|&v| v as f32));
            }
            f.extend([c.texel as f32, t, 0.0, 0.0]);
        }
        None => {
            f.extend([0.0; 12]);
            f.extend([0.0, 1.0, 0.0, 0.0]);
        }
    }
    debug_assert_eq!(f.len() * 4, LOOKUP_SIZE as usize);
    f.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// The lookup's functions, over `SL` (the uniform block), the maps `sl_maps` (one layer a
/// cascade) and the comparison sampler `sl_cmp`, which the user declares. `sl_visibility(p, n)`:
/// how much of the sun reaches the view-space point `p` whose face's normal (toward the camera)
/// is `n`, 1 lit, 0 shadowed; lit past the last cascade (faded to it) and outside every map.
pub const LOOKUP_FNS: &str = "
struct SunLookup {
    frustum: vec4<f32>,
    depth: vec4<f32>,
    sun: vec4<f32>,
    splits: vec4<f32>,
    texel: vec4<f32>,
    extra: vec4<f32>,
    misc: vec4<f32>,
    thin: vec4<f32>,
    m: array<vec4<f32>, 16>,
    fm: array<vec4<f32>, 3>,
    far: vec4<f32>,
    fm_old: array<vec4<f32>, 3>,
    far_old: vec4<f32>,
};

fn sl_linear(d: f32) -> f32 {
    return SL.depth.x * SL.depth.y / (SL.depth.y - d * (SL.depth.y - SL.depth.x));
}

// The view-space point at Direct3D pixel position `xy` (whole numbers at the pixel centres) and
// depth value `d`.
fn sl_point(xy: vec2<f32>, d: f32) -> vec3<f32> {
    let z = sl_linear(d);
    let uv = xy / SL.depth.zw;
    return vec3<f32>(mix(SL.frustum.x, SL.frustum.y, uv.x) * z, mix(SL.frustum.w, SL.frustum.z, uv.y) * z, z);
}

fn sl_to_map(k: i32, p: vec3<f32>) -> vec3<f32> {
    let q = vec4<f32>(p, 1.0);
    return vec3<f32>(dot(SL.m[k * 4], q), dot(SL.m[k * 4 + 1], q), dot(SL.m[k * 4 + 2], q));
}

fn sl_tap(k: i32, uv: vec2<f32>, r: f32) -> f32 {
    return textureSampleCompareLevel(sl_maps, sl_cmp, uv, k, r);
}

fn sl_size(_k: i32) -> vec2<f32> {
    return vec2<f32>(textureDimensions(sl_maps));
}

// Map `k`'s soft edge at `p`: nine of the hardware's filtered comparisons a texel apart, weighted
// 1 2 1 by 1 2 1 (a fixed kernel about four texels wide; no noise, nothing that moves).
fn sl_filter(k: i32, p: vec3<f32>, bias: f32) -> f32 {
    return sl_filter_layer(k, k, p, bias);
}

// [`sl_filter`] reading layer `layer` of the maps through cascade `k`'s matrix (the characters'
// layer of a cascade, `CHAR_FIRST + k`).
fn sl_filter_layer(k: i32, layer: i32, p: vec3<f32>, bias: f32) -> f32 {
    let l = sl_to_map(k, p);
    let uv = vec2<f32>(l.x * 0.5 + 0.5, 0.5 - l.y * 0.5);
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) || l.z >= 1.0) {
        return 1.0;
    }
    let t = 1.0 / sl_size(k);
    let r = l.z - bias;
    var sum = 0.0;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let w = f32((2 - abs(i)) * (2 - abs(j)));
            sum += w * sl_tap(layer, uv + vec2<f32>(f32(i), f32(j)) * t, r);
        }
    }
    return sum / 16.0;
}

// How much of a character's shadow (in its own layer, [`sl_chars_in`]) falls round view-space point
// `p` of cascade `k`: 1 where a character stands between it and the sun within a few texels
// (nine taps four texels apart), 0 where none does.
fn sl_chars_cover_in(k: i32, p: vec3<f32>) -> f32 {
    if (!sl_chars_in(k)) {
        return 0.0;
    }
    let l = sl_to_map(k, p);
    let uv = vec2<f32>(l.x * 0.5 + 0.5, 0.5 - l.y * 0.5);
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) || l.z >= 1.0) {
        return 0.0;
    }
    let t = 4.0 / sl_size(k);
    var lit = 1.0;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            lit = min(lit, sl_tap(CHAR_FIRST + k, uv + vec2<f32>(f32(i), f32(j)) * t, l.z));
        }
    }
    return 1.0 - lit;
}

// Where the characters' own shadows replace the game's projected actor shadows at view-space point
// `p`: their cover in its cascade, blended into the next one's over the band where the two meet;
// in the last one it fades out with the visibility's own fade into the far map (which has no
// characters, [`sl_visibility`]), so ours and the game's shadow add up to one shadow there.
fn sl_chars_cover(p: vec3<f32>) -> f32 {
    let z = p.z;
    if (SL.sun.w <= 0.0 || z <= 0.0 || z >= SL.splits[CHAR_LAYERS - 1]) {
        return 0.0;
    }
    var k = CHAR_LAYERS - 1;
    for (var j = CHAR_LAYERS - 2; j >= 0; j--) {
        if (z < SL.splits[j]) {
            k = j;
        }
    }
    var v = sl_chars_cover_in(k, p);
    if (k == CHAR_LAYERS - 1) {
        return v * (1.0 - saturate((z - SL.extra.z) / (SL.splits.w - SL.extra.z)));
    }
    let far = SL.splits[k];
    var near = SL.depth.x;
    if (k > 0) {
        near = SL.splits[k - 1];
    }
    let band = SL.extra.w * (far - near);
    let t = saturate((z - (far - band)) / band);
    if (t > 0.0) {
        v = mix(v, sl_chars_cover_in(k + 1, p), t);
    }
    return v;
}

// Whether cascade `k` has its characters' layer this frame (`SL.misc.z`, a bit a cascade).
fn sl_chars_in(k: i32) -> bool {
    return k < CHAR_LAYERS && ((u32(SL.misc.z) >> u32(k)) & 1u) != 0u;
}

// How much of the sun the thin casters (cables) over map `k`'s point `l` take away: their
// coverage in a tent of three of its texels, their depth and the width drawn from the sums. A
// strand `d` units over the receiver casts a band `SUN_WIDTH d` wide (the sun's own width): where
// that is wider than the band the map shows, the coverage is spread over it (a high cable's shadow
// is fainter); none on the strand itself.
fn sl_thin(k: i32, l: vec3<f32>) -> f32 {
    let texel = SL.thin[k];
    let uv = vec2<f32>(l.x * 0.5 + 0.5, 0.5 - l.y * 0.5);
    if (texel <= 0.0 || any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) || l.z >= 1.0) {
        return 0.0;
    }
    let t = 0.5 / vec2<f32>(textureDimensions(sl_thin_maps));
    var s = textureSampleLevel(sl_thin_maps, sl_lin, uv + vec2<f32>(-t.x, -t.y), k, 0.0);
    s += textureSampleLevel(sl_thin_maps, sl_lin, uv + vec2<f32>(t.x, -t.y), k, 0.0);
    s += textureSampleLevel(sl_thin_maps, sl_lin, uv + vec2<f32>(-t.x, t.y), k, 0.0);
    s += textureSampleLevel(sl_thin_maps, sl_lin, uv + vec2<f32>(t.x, t.y), k, 0.0);
    s = s * 0.25;
    if (s.x < 1e-3 || s.w < 1e-3) {
        return 0.0;
    }
    let d = (l.z - 0.5 - s.y / s.x) * 2.0 * DEPTH_RANGE;
    let band = s.z / s.x + 0.5 * texel;
    let near = saturate((d - THIN_NEAR) / THIN_NEAR);
    return min(s.w, 1.0) * min(1.0, band / max(d * SUN_WIDTH, 1e-3)) * near;
}

fn sl_in(k: i32, p: vec3<f32>, n: vec3<f32>) -> f32 {
    let texel = SL.texel[k];
    // The receiver moved along its face's normal by a part of a texel that grows as the face
    // turns from the sun, and a depth allowance of a texel plus its slope (at most two).
    let c = clamp(dot(n, SL.sun.xyz), 0.0, 1.0);
    let s = sqrt(1.0 - c * c);
    let offset = NORMAL_OFFSET * texel * s;
    let slope = min(s / max(c, 0.05), SLOPE_MAX);
    let bias = (DEPTH_BIAS + slope) * texel / (2.0 * DEPTH_RANGE);
    let q = p + n * offset;
    var v = sl_filter(k, q, bias);
    // The characters, drawn each frame into their own layer (the nearer of the two casts): a
    // character's own lit draw (SL_SKIN 1) allows `SL.misc.w` units more: its pose in the layer
    // is a frame old (the frame's largest character step along the sun's rays).
    if (sl_chars_in(k)) {
        let allow = SL_SKIN * SL.misc.w / (2.0 * DEPTH_RANGE);
        v = min(v, sl_filter_layer(k, CHAR_FIRST + k, q, bias + allow));
    }
    return v * (1.0 - sl_thin(k, sl_to_map(k, q)));
}

// The far map's (`fm`, texel `far.x`; 1 lit when there is none) at the view-space point `p` whose
// face's normal is `n`: as a cascade's, with its own texel and depth range, faded to lit from
// FAR_EDGE to FAR_EDGE_END of its half width measured from the camera (the camera's own place in
// the map: the rows' last column), and of its half depth: no straight line where it ends, at any
// sun.
fn sl_far(p: vec3<f32>, n: vec3<f32>) -> f32 {
    let now = sl_far_in(p, n, SL.fm[0], SL.fm[1], SL.fm[2], SL.far.x, 0);
    // A few frames after a redraw: blended from the map before (no step where the two differ).
    if (SL.far_old.y < 1.0 && SL.far_old.x > 0.0) {
        let was = sl_far_in(p, n, SL.fm_old[0], SL.fm_old[1], SL.fm_old[2], SL.far_old.x, 1);
        return mix(was, now, SL.far_old.y);
    }
    return now;
}

// One far map's (`which`: 0 the one drawn last, 1 the one before) through its rows `m0`, `m1`,
// `m2` and texel.
fn sl_far_in(p: vec3<f32>, n: vec3<f32>, m0: vec4<f32>, m1: vec4<f32>, m2: vec4<f32>, texel: f32, which: i32) -> f32 {
    if (texel <= 0.0) {
        return 1.0;
    }
    let c = clamp(dot(n, SL.sun.xyz), 0.0, 1.0);
    let s = sqrt(1.0 - c * c);
    let slope = min(s / max(c, 0.05), FAR_SLOPE_MAX);
    let q = vec4<f32>(p + n * (NORMAL_OFFSET * texel * s), 1.0);
    let l = vec3<f32>(dot(m0, q), dot(m1, q), dot(m2, q));
    let rim = max(
        max(abs(l.x - m0.w), abs(l.y - m1.w)),
        abs(2.0 * l.z - 1.0)
    );
    let fade = saturate((rim - FAR_EDGE) / (FAR_EDGE_END - FAR_EDGE));
    if (fade >= 1.0 || max(abs(l.x), abs(l.y)) >= 1.0 || l.z >= 1.0 || l.z <= 0.0) {
        return 1.0;
    }
    let uv = vec2<f32>(l.x * 0.5 + 0.5, 0.5 - l.y * 0.5);
    let r = l.z - (DEPTH_BIAS + slope) * texel / (2.0 * FAR_DEPTH);
    let t = 1.0 / vec2<f32>(textureDimensions(sl_far_map));
    var sum = 0.0;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let w = f32((2 - abs(i)) * (2 - abs(j)));
            let at = uv + vec2<f32>(f32(i), f32(j)) * t;
            if (which == 0) {
                sum += w * textureSampleCompareLevel(sl_far_map, sl_cmp, at, r);
            } else {
                sum += w * textureSampleCompareLevel(sl_far_old, sl_cmp, at, r);
            }
        }
    }
    return mix(sum / 16.0, 1.0, fade);
}

fn sl_visibility(p: vec3<f32>, n: vec3<f32>) -> f32 {
    let z = p.z;
    if (SL.sun.w <= 0.0 || z <= 0.0) {
        return 1.0;
    }
    // Past the cascades: the far map alone.
    if (z >= SL.splits.w) {
        return sl_far(p, n);
    }
    var k = 3;
    if (z < SL.splits.x) {
        k = 0;
    } else if (z < SL.splits.y) {
        k = 1;
    } else if (z < SL.splits.z) {
        k = 2;
    }
    var v = sl_in(k, p, n);
    // Near a cascade's far end, blended into the next one, so no line shows where they meet.
    if (k < 3) {
        let far = SL.splits[k];
        var near = SL.depth.x;
        if (k > 0) {
            near = SL.splits[k - 1];
        }
        let band = SL.extra.w * (far - near);
        let t = saturate((z - (far - band)) / band);
        if (t > 0.0) {
            v = mix(v, sl_in(k + 1, p, n), t);
        }
    }
    // Toward the last cascade's far end, blended into the far map (lit where there is none).
    let fade = saturate((z - SL.extra.z) / (SL.splits.w - SL.extra.z));
    var beyond = 1.0;
    if (fade > 0.0) {
        beyond = sl_far(p, n);
    }
    return mix(v, beyond, fade);
}
";

/// The lighting variants' declarations and entry (`crate::sm::wgsl::convert_with_sun`): bind
/// group 3 (the lookup's block at a dynamic offset, the four maps, the comparison sampler),
/// `sun_lit`, and `sun_visibility(frag)` from the pixel's own position and depth, its face's
/// normal from the position's derivatives (called in uniform control flow).
pub const LOOKUP: &str = "
@group(3) @binding(0) var<uniform> SL: SunLookup;
@group(3) @binding(1) var sl_maps: texture_depth_2d_array;
@group(3) @binding(2) var sl_cmp: sampler_comparison;
@group(3) @binding(3) var sl_thin_maps: texture_2d_array<f32>;
@group(3) @binding(4) var sl_lin: sampler;
@group(3) @binding(5) var sl_far_map: texture_depth_2d;
@group(3) @binding(6) var sl_far_old: texture_depth_2d;
var<private> sun_chars: f32 = 0.0;
var<private> sun_lit: f32 = 1.0;

fn sun_visibility(frag: vec4<f32>) -> f32 {
    // Direct3D 9's pixel centres are on whole coordinates (the vertex shaders move half a pixel).
    let p = sl_point(frag.xy - vec2<f32>(0.5), frag.z);
    // Where a character's own shadow falls this frame, the game's projected actor shadows are left
    // out (read as lit): one shadow a character. Elsewhere (a character not cast this frame, past
    // the cascades) they stay (review of #726, round 2).
    sun_chars = sl_chars_cover(p);
    var n = cross(dpdx(p), dpdy(p));
    let l = length(n);
    if (l < 1e-12) {
        n = -normalize(p);
    } else {
        n = n / l;
    }
    if (dot(n, p) > 0.0) {
        n = -n;
    }
    return sl_visibility(p, n);
}
";

/// The vertex-lit variants' declarations and entry: as [`LOOKUP`], and `sun_visibility_clip(o)` at
/// the vertex's clip-space place `o` (Direct3D 9's projection: w is the view depth), with no
/// normal (the depth allowance alone; the grass the variants light has no face to speak of).
pub const LOOKUP_VERTEX: &str = "
@group(3) @binding(0) var<uniform> SL: SunLookup;
@group(3) @binding(1) var sl_maps: texture_depth_2d_array;
@group(3) @binding(2) var sl_cmp: sampler_comparison;
@group(3) @binding(3) var sl_thin_maps: texture_2d_array<f32>;
@group(3) @binding(4) var sl_lin: sampler;
@group(3) @binding(5) var sl_far_map: texture_depth_2d;
@group(3) @binding(6) var sl_far_old: texture_depth_2d;
var<private> sun_lit: f32 = 1.0;

fn sun_visibility_clip(o: vec4<f32>) -> f32 {
    if (o.w <= 0.0) {
        return 1.0;
    }
    let ndc = o.xy / o.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let p = vec3<f32>(mix(SL.frustum.x, SL.frustum.y, uv.x) * o.w, mix(SL.frustum.w, SL.frustum.z, uv.y) * o.w, o.w);
    return sl_visibility(p, SL.sun.xyz);
}
";

/// The vertex-lit variants' WGSL addition: the constants, [`LOOKUP_VERTEX`] and [`LOOKUP_FNS`].
pub fn lookup_wgsl_vertex(skinned: bool) -> String {
    format!("{}{LOOKUP_VERTEX}{LOOKUP_FNS}", lookup_consts(skinned))
}

/// The lighting variants' WGSL addition: the constants, [`LOOKUP`] and [`LOOKUP_FNS`]; for a
/// character's own lit draw (`skinned`) the characters' layers take [`SKIN_RECEIVER_BIAS`] more.
pub fn lookup_wgsl(skinned: bool) -> String {
    format!("{}{LOOKUP}{LOOKUP_FNS}", lookup_consts(skinned))
}

/// The constants [`LOOKUP_FNS`] reads.
fn lookup_consts(skinned: bool) -> String {
    format!(
        "const SL_SKIN: f32 = {:?};\nconst NORMAL_OFFSET: f32 = {NORMAL_OFFSET:?};\n\
         const DEPTH_BIAS: f32 = {DEPTH_BIAS:?};\n\
         const SLOPE_MAX: f32 = {SLOPE_MAX:?};\nconst DEPTH_RANGE: f32 = {:?};\n\
         const SUN_WIDTH: f32 = {SUN_WIDTH:?};\nconst THIN_NEAR: f32 = {THIN_NEAR:?};\n\
         const FAR_DEPTH: f32 = {:?};\nconst FAR_EDGE: f32 = {FAR_EDGE:?};\n\
         const FAR_EDGE_END: f32 = {FAR_EDGE_END:?};\nconst FAR_SLOPE_MAX: f32 = {FAR_SLOPE_MAX:?};\n\
         const CHAR_FIRST: i32 = {};\nconst CHAR_LAYERS: i32 = {};\n",
        if skinned { 1.0f32 } else { 0.0 },
        DEPTH_RANGE as f32,
        FAR_DEPTH as f32,
        CASCADES,
        CHAR_LAYERS
    )
}

const STEP: &str = "
@group(0) @binding(0) var<uniform> SL: SunLookup;
@group(0) @binding(1) var depth_tex: DEPTH_TYPE;
@group(0) @binding(2) var sl_maps: texture_depth_2d_array;
@group(0) @binding(3) var sl_cmp: sampler_comparison;
@group(0) @binding(4) var sl_thin_maps: texture_2d_array<f32>;
@group(0) @binding(5) var sl_lin: sampler;
@group(0) @binding(6) var sl_far_map: texture_depth_2d;
@group(0) @binding(7) var sl_far_old: texture_depth_2d;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}

fn depth_at(xy: vec2<i32>) -> f32 {
    let c = clamp(xy, vec2<i32>(0), vec2<i32>(SL.depth.zw) - 1);
    return textureLoad(depth_tex, c, 0);
}

// Direct3D 9's pixel centres are on whole coordinates (each vertex shader moves its position half
// a pixel, `sm::wgsl`): the depth at pixel `xy` is the scene at `xy` itself, and sample 0 lies
// `extra.xy` from it.
fn point_at(xy: vec2<i32>) -> vec3<f32> {
    return sl_point(vec2<f32>(xy) + SL.extra.xy, depth_at(xy));
}

// The normal at `c` (its point `pc`), toward the camera, from the nearer neighbour on each axis.
fn normal_at(c: vec2<i32>, pc: vec3<f32>) -> vec3<f32> {
    let pl = point_at(c - vec2<i32>(1, 0));
    let pr = point_at(c + vec2<i32>(1, 0));
    let pu = point_at(c - vec2<i32>(0, 1));
    let pd = point_at(c + vec2<i32>(0, 1));
    let dx = select(pr - pc, pc - pl, abs(pl.z - pc.z) < abs(pr.z - pc.z));
    let dy = select(pd - pc, pc - pu, abs(pu.z - pc.z) < abs(pd.z - pc.z));
    var n = normalize(cross(dx, dy));
    if (dot(n, pc) > 0.0) {
        n = -n;
    }
    return n;
}

@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let c = vec2<i32>(at.xy);
    let d = depth_at(c);
    let pc = point_at(c);
    if (d >= 1.0 || SL.sun.w <= 0.0 || pc.z >= SL.splits.w) {
        if (VIEW != 0u) {
            return vec4<f32>(1.0, 1.0, 1.0, 1.0);
        }
        discard;
    }
    let n = normal_at(c, pc);
    let facing = dot(n, SL.sun.xyz);
    var k = 3;
    if (pc.z < SL.splits.x) {
        k = 0;
    } else if (pc.z < SL.splits.y) {
        k = 1;
    } else if (pc.z < SL.splits.z) {
        k = 2;
    }
    // `NV_SUN_SHADOWS_VIEW=cascades` (captures only): each cascade's own tint (red, green, blue,
    // yellow nearest first), dark where shadowed, half where the face is turned from the sun.
    var tint = array<vec3<f32>, 4>(vec3<f32>(1.0, 0.55, 0.55), vec3<f32>(0.55, 1.0, 0.55), vec3<f32>(0.55, 0.55, 1.0), vec3<f32>(1.0, 1.0, 0.45));
    // Faces away from the sun are in the game's own shade already.
    if (facing <= 0.0) {
        if (VIEW != 0u) {
            return vec4<f32>(tint[k] * 0.5, 1.0);
        }
        discard;
    }
    let lit = sl_visibility(pc, n);
    if (VIEW != 0u) {
        return vec4<f32>(tint[k] * (0.15 + 0.85 * lit), 1.0);
    }
    let shade = 1.0 - SL.misc.x * (1.0 - lit) * saturate(facing * 5.0);
    if (shade >= 0.999) {
        discard;
    }
    return vec4<f32>(shade, shade, shade, 1.0);
}
";

/// The debug step's WGSL, for a multisampled scene depth or not.
pub fn step_shader(multisampled_depth: bool) -> String {
    step_shader_with(multisampled_depth, view())
}

/// [`step_shader`] with the view `view` ([`view`]).
pub fn step_shader_with(multisampled_depth: bool, view: u32) -> String {
    let depth_type = if multisampled_depth {
        "texture_depth_multisampled_2d"
    } else {
        "texture_depth_2d"
    };
    format!(
        "{}const VIEW: u32 = {view}u;\n{}{LOOKUP_FNS}",
        lookup_consts(false),
        STEP.replace("DEPTH_TYPE", depth_type)
    )
}

/// `NV_SUN_SHADOWS_VIEW=cascades` (diagnostic captures only, not a player setting): the scene replaced
/// by each cascade's tint, dark where shadowed; read once; 0 otherwise.
pub fn view() -> u32 {
    static VIEW: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *VIEW.get_or_init(|| {
        match std::env::var("NV_SUN_SHADOWS_VIEW")
            .as_deref()
            .map(str::trim)
        {
            Ok("cascades") => 1,
            _ => 0,
        }
    })
}

/// `NV_SUN_SHADOWS=debug` (diagnostic, not a player setting): the maps shown by the full-screen debug
/// step laid over the finished scene instead of inside the lighting; read once.
pub fn debug_step() -> bool {
    static DEBUG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    MODE.load(Ordering::Relaxed) == 2
        || *DEBUG.get_or_init(|| {
            std::env::var("NV_SUN_SHADOWS").is_ok_and(|v| v.trim() == "debug")
                || std::env::var("NV_SUN_SHADOWS_VIEW").is_ok_and(|v| v.trim() == "cascades")
        })
}

/// `NV_SUN_SHADOWS_VIEW=grey` (diagnostic captures only): every lit pixel shader's output replaced by the
/// sun's visibility at the pixel as grey (white lit, black shadowed); read once.
pub fn grey_view() -> bool {
    static GREY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *GREY.get_or_init(|| std::env::var("NV_SUN_SHADOWS_VIEW").is_ok_and(|v| v.trim() == "grey"))
}

/// An IEEE half float as a float.
pub fn half_to_f32(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exp = i32::from((h >> 10) & 0x1f);
    let frac = f32::from(h & 0x3ff);
    sign * match exp {
        0 => frac * 2f32.powi(-24),
        31 if frac == 0.0 => f32::INFINITY,
        31 => f32::NAN,
        _ => (1.0 + frac / 1024.0) * 2f32.powi(exp - 15),
    }
}

/// Alpha-tested casters (cut-outs: fences, bushes, trees' leaves) are drawn into this many
/// cascades: all of them, so a tree or a fence casts as far as the cascades reach (past them, the
/// far map takes the large ones whole).
pub const CUTOUT_CASCADES: usize = CASCADES;
/// The level bias a cut-out caster's textures are read with in the maps: far below any level, so
/// the top level (the texture's own alpha, not a smaller level's average) decides what casts.
pub const CUTOUT_BIAS: f32 = -16.0;

/// The maps' format.
pub const MAP_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// What the step is run on: the scene's colour target and depth surface.
pub(crate) struct Targets<'a> {
    pub colour: &'a wgpu::TextureView,
    pub colour_format: wgpu::TextureFormat,
    pub depth: &'a wgpu::TextureView,
    pub samples: u32,
}

/// The sun shadows' GPU objects, made at first use.
pub(crate) struct Gpu {
    /// The maps the lookups read (the still casters' maps with the moving casters drawn over a
    /// copy), their textures, and the still casters' maps, drawn again only when needed.
    pub maps: Vec<wgpu::TextureView>,
    live: wgpu::Texture,
    statics: wgpu::Texture,
    static_views: Vec<wgpu::TextureView>,
    /// The maps the lookups read, as one array (a layer a cascade).
    array: wgpu::TextureView,
    /// What each map was last drawn for.
    pub drawn: [Option<Cascade>; CASCADES],
    /// Whether each map the lookups read holds moving casters drawn over its still map's copy.
    live_moving: [bool; CASCADES],
    /// The thin casters' coverage maps ([`THIN_SIZE`], [`THIN_FORMAT`]): a layer each cascade,
    /// as one array; whether each layer holds any (the lookups skip an empty one) and whether a
    /// moving one (drawn again each frame while one does); the pipeline that draws their quads
    /// ([`thin_quads`]), the sampler the lookups filter them with, and the quads' buffer.
    thin_views: Vec<wgpu::TextureView>,
    thin_array: wgpu::TextureView,
    pub thin_in: [bool; CASCADES],
    thin_moving: [bool; CASCADES],
    thin_pipe: Option<wgpu::RenderPipeline>,
    linear: wgpu::Sampler,
    thin_quads: Option<wgpu::Buffer>,
    compare: wgpu::Sampler,
    uniforms: wgpu::Buffer,
    #[allow(clippy::type_complexity)]
    apply: Vec<(
        (bool, wgpu::TextureFormat, u32),
        wgpu::BindGroupLayout,
        wgpu::RenderPipeline,
    )>,
    /// The ring of the casters' register blocks (header, then float constants, each at a dynamic
    /// offset) and its group in the device's register layout.
    ring: Option<(wgpu::Buffer, wgpu::BindGroup, u64)>,
    /// The depth-only pipelines, in the order the device made them.
    pub pipelines: Vec<Option<wgpu::RenderPipeline>>,
    /// The lighting variants' bind group 3 ([`LOOKUP`]): its layout, the ring of lookup blocks
    /// (one slot a frame, [`LIGHT_SLOTS`] in turn, at a dynamic offset) and the group.
    pub light_layout: wgpu::BindGroupLayout,
    pub light_ring: wgpu::Buffer,
    /// (One group for each far map: the lookups read the front one, [`Gpu::light_group`].)
    light_groups: [wgpu::BindGroup; 2],
    /// The far maps ([`far_place`], [`FAR_SIZE`]): two, the lookups reading the front one while a
    /// redraw goes into the other over [`FAR_SLICES`] frames (`far_back`: what it is drawn for and
    /// the next slice), then swapped; what the front one was drawn for (none: not drawn, or no
    /// casters: the lookups leave it out), and how many redraws were finished.
    far_views: [wgpu::TextureView; 2],
    far_front: usize,
    pub far_back: Option<(Cascade, u32)>,
    pub far_drawn: Option<Cascade>,
    /// The map before the front one and what it was drawn for, while the front one is blended in
    /// over it ([`FAR_FADE_FRAMES`]; none once a new redraw is drawn over it), and the frames since
    /// the swap.
    pub far_old: Option<Cascade>,
    pub far_fade: u32,
    pub far_draws: u64,
    /// The cascades whose characters' layer holds this frame's characters (a bit each).
    pub chars_in: u32,
    /// Whether the maps have the characters' layers (made with the characters on).
    char_layers: bool,
    /// The characters' allowance this frame ([`skin_allowance`], game units).
    pub chars_allow: f32,
}

/// A lookup block's slot in the lighting variants' ring, and the slots: a frame writes its own
/// slot, so draws of a frame still on their way read theirs.
pub const LIGHT_SLOT: u64 = LOOKUP_SIZE.div_ceil(256) * 256;
pub const LIGHT_SLOTS: u64 = 4;

/// The lighting variants' bind group 3 layout: the lookup block (dynamic offset), the maps, the
/// comparison sampler; fragment stage.
pub(crate) fn light_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let mut entries = vec![wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: true,
            min_binding_size: std::num::NonZeroU64::new(LOOKUP_SIZE),
        },
        count: None,
    }];
    entries.push(wgpu::BindGroupLayoutEntry {
        binding: 1,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Depth,
            view_dimension: wgpu::TextureViewDimension::D2Array,
            multisampled: false,
        },
        count: None,
    });
    entries.push(wgpu::BindGroupLayoutEntry {
        binding: 2,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
        count: None,
    });
    entries.extend(thin_entries(3, wgpu::ShaderStages::VERTEX_FRAGMENT));
    entries.push(far_entry(5, wgpu::ShaderStages::VERTEX_FRAGMENT));
    entries.push(far_entry(6, wgpu::ShaderStages::VERTEX_FRAGMENT));
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("sun shadow lookup"),
        entries: &entries,
    })
}

/// The far map's layout entry at `binding`.
fn far_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Depth,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

/// The thin casters' coverage maps' layout entries at `first` and `first + 1`: the array and its
/// filtering sampler.
fn thin_entries(first: u32, visibility: wgpu::ShaderStages) -> [wgpu::BindGroupLayoutEntry; 2] {
    [
        wgpu::BindGroupLayoutEntry {
            binding: first,
            visibility,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2Array,
                multisampled: false,
            },
            count: None,
        },
        wgpu::BindGroupLayoutEntry {
            binding: first + 1,
            visibility,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        },
    ]
}

/// The quads' WGSL ([`thin_quads`]): placed as given; one, their depth and their band added into the
/// layer's red, green and blue (the band and depth where the cables are), their coverage into its
/// alpha (with a ribbon's, [`Gpu::make_pipeline`]'s coverage pipeline).
const THIN_DRAW: &str = "
struct Q {
    @builtin(position) at: vec4<f32>,
    @location(0) v: vec3<f32>,
};

@vertex fn vs(@location(0) p: vec2<f32>, @location(1) c: vec3<f32>) -> Q {
    var q: Q;
    q.at = vec4<f32>(p, 0.5, 1.0);
    q.v = c;
    return q;
}

@fragment fn fs(q: Q) -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, q.v.x, q.v.z, q.v.y);
}
";

/// A map's casters: each one's draw, place, and register offsets (vertex, pixel).
type MapList<'a> = Vec<(&'a Draw, World, [u32; 2])>;

/// The register ring's alignment (wgpu's dynamic uniform offsets).
const ALIGN: usize = 256;

/// The pipeline that draws the thin casters' quads into a coverage layer, added up (with the
/// driver's `cache` where there is one): made at a device's start on a thread of its own
/// ([`Gpu::give_thin_pipeline`]).
pub(crate) fn thin_pipeline(
    device: &wgpu::Device,
    cache: Option<&wgpu::PipelineCache>,
) -> wgpu::RenderPipeline {
    crate::made_here::pipeline();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("sun shadow thin casters"),
        source: wgpu::ShaderSource::Wgsl(THIN_DRAW.into()),
    });
    let add = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    // Coverage: the most of what is drawn over a texel, not the sum. Added (review of #693),
    // the wires of a telegraph line, a few units apart but within one of the coverage map's
    // texels (2 to 8 units in the far cascades) and its tent filter, merged into one band as
    // dark as their sum: heavy dark lines at Goodsprings (thin/crop-th3-on-9835.png against
    // crop-th-on-9835.png, 2026-11-17), where the real wires cast separate faint lines.
    let most = wgpu::BlendComponent {
        operation: wgpu::BlendOperation::Max,
        ..add
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("sun shadow thin casters"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 20,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x3],
            })],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: THIN_FORMAT,
                blend: Some(wgpu::BlendState {
                    color: add,
                    alpha: most,
                }),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache,
    })
}

/// The bytes of the maps a [`Gpu`] holds: the lookups' maps (a layer a cascade, and the characters'
/// layers with `characters`), the still casters' maps, the thin casters' coverage maps and the two
/// far maps (256 MB with the characters, 192 MB without).
pub const fn map_bytes(characters: bool) -> u64 {
    let map = SIZE as u64 * SIZE as u64 * 4;
    let live = (CASCADES + if characters { CHAR_LAYERS } else { 0 }) as u64 * map;
    let statics = CASCADES as u64 * map;
    let thin = CASCADES as u64 * THIN_SIZE as u64 * THIN_SIZE as u64 * 8;
    let far = 2 * FAR_SIZE as u64 * FAR_SIZE as u64 * 4;
    live + statics + thin + far
}

impl Gpu {
    /// The maps ([`map_bytes`]) and what draws them. Made once a run: switched off by the player, a
    /// device keeps them (`crate::device`), and switching them on again restarts them
    /// ([`Gpu::restart`]): nothing is made again.
    pub(crate) fn new(device: &wgpu::Device, characters: bool) -> Gpu {
        crate::made_here::texture();
        // One texture of a layer a cascade (one binding, one sample instruction a tap), for the
        // maps the lookups read and for the still casters' maps.
        let texture = |label, count: usize| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: SIZE,
                    height: SIZE,
                    depth_or_array_layers: count as u32,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: MAP_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_SRC
                    | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let layers = |t: &wgpu::Texture, count: usize| -> Vec<wgpu::TextureView> {
            (0..count as u32)
                .map(|k| {
                    t.create_view(&wgpu::TextureViewDescriptor {
                        dimension: Some(wgpu::TextureViewDimension::D2),
                        base_array_layer: k,
                        array_layer_count: Some(1),
                        ..Default::default()
                    })
                })
                .collect()
        };
        // The maps the lookups read: a layer a cascade, then the characters' layers ([`CHAR_LAYERS`]).
        // (The characters' layers only with the characters on: 64 MB.)
        let char_layers = if characters { CHAR_LAYERS } else { 0 };
        let live = texture("sun shadow maps", CASCADES + char_layers);
        let statics = texture("sun shadow maps (still casters)", CASCADES);
        let maps = layers(&live, CASCADES + char_layers);
        let static_views = layers(&statics, CASCADES);
        let array = live.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let compare = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("sun shadow compare"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let thin = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("sun shadow thin casters"),
            size: wgpu::Extent3d {
                width: THIN_SIZE,
                height: THIN_SIZE,
                depth_or_array_layers: CASCADES as u32,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: THIN_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let thin_views = layers(&thin, CASCADES);
        let thin_array = thin.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let linear = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("sun shadow thin casters"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let far_view = || {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("sun shadow far map"),
                    size: wgpu::Extent3d {
                        width: FAR_SIZE,
                        height: FAR_SIZE,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: MAP_FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let far_views = [far_view(), far_view()];
        let light_layout = light_layout(device);
        let light_ring = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sun shadow lookup"),
            size: LIGHT_SLOT * LIGHT_SLOTS,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let maps: Vec<wgpu::TextureView> = maps;
        let light_group = |far_view: &wgpu::TextureView, far_old: &wgpu::TextureView| {
            let entries = [
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &light_ring,
                        offset: 0,
                        size: std::num::NonZeroU64::new(LOOKUP_SIZE),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&array),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&compare),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&thin_array),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&linear),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(far_view),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(far_old),
                },
            ];
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("sun shadow lookup"),
                layout: &light_layout,
                entries: &entries,
            })
        };
        let light_groups = [
            light_group(&far_views[0], &far_views[1]),
            light_group(&far_views[1], &far_views[0]),
        ];
        // The state of what is drawn is [`Gpu::restart`]'s: a fresh start's and a restart's are
        // one.
        Gpu {
            maps,
            live,
            statics,
            static_views,
            array,
            drawn: [None; CASCADES],
            live_moving: [false; CASCADES],
            thin_views,
            thin_array,
            thin_in: [false; CASCADES],
            thin_moving: [false; CASCADES],
            thin_pipe: None,
            linear,
            thin_quads: None,
            compare,
            light_layout,
            light_ring,
            light_groups,
            uniforms: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("sun shadow step"),
                size: LOOKUP_SIZE,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            apply: Vec::new(),
            ring: None,
            pipelines: Vec::new(),
            far_views,
            far_front: 0,
            far_back: None,
            far_old: None,
            far_fade: 0,
            far_drawn: None,
            far_draws: 0,
            chars_in: 0,
            char_layers: characters,
            chars_allow: 0.0,
        }
        .restart()
    }

    /// The same maps and what draws them as a fresh start has them ([`Gpu::new`]; the player
    /// switched the sun shadows on again): nothing drawn and nothing on its way, the far maps and
    /// the characters' layers left out; the textures, buffers, groups and pipelines kept. What the
    /// maps still hold from before is never read: the lookups take a map only once it is drawn
    /// again (`drawn`, `far_drawn`, `thin_in`, `chars_in`).
    pub(crate) fn restart(self) -> Gpu {
        let Gpu {
            maps,
            live,
            statics,
            static_views,
            array,
            drawn: _,
            live_moving: _,
            thin_views,
            thin_array,
            thin_in: _,
            thin_moving: _,
            thin_pipe,
            linear,
            thin_quads,
            compare,
            uniforms,
            apply,
            ring,
            pipelines,
            light_layout,
            light_ring,
            light_groups,
            far_views,
            far_front: _,
            far_back: _,
            far_drawn: _,
            far_old: _,
            far_fade: _,
            far_draws: _,
            chars_in: _,
            char_layers,
            chars_allow: _,
        } = self;
        Gpu {
            maps,
            live,
            statics,
            static_views,
            array,
            drawn: [None; CASCADES],
            live_moving: [false; CASCADES],
            thin_views,
            thin_array,
            thin_in: [false; CASCADES],
            thin_moving: [false; CASCADES],
            thin_pipe,
            linear,
            thin_quads,
            compare,
            uniforms,
            apply,
            ring,
            pipelines,
            light_layout,
            light_ring,
            light_groups,
            far_views,
            far_front: 0,
            far_back: None,
            far_drawn: None,
            far_old: None,
            far_fade: FAR_FADE_FRAMES,
            far_draws: 0,
            chars_in: 0,
            char_layers,
            chars_allow: SKIN_RECEIVER_BIAS as f32,
        }
    }

    /// The thin casters' pipeline, made on a thread of the device's at its start
    /// ([`thin_pipeline`]): used from now on (none is made here unless the cables are drawn before
    /// it came, which a frame of play never is).
    pub(crate) fn give_thin_pipeline(&mut self, made: wgpu::RenderPipeline) {
        if self.thin_pipe.is_none() {
            self.thin_pipe = Some(made);
        }
    }

    /// Tests: whether the thin casters' pipeline is there.
    pub(crate) fn has_thin_pipeline(&self) -> bool {
        self.thin_pipe.is_some()
    }

    /// A depth-only pipeline drawing with the vertex module `module` (a converted game vertex
    /// shader) from vertex buffers `buffers` (stride and attributes by slot), culling `cull` (the
    /// draw's own: a two-sided material none), in `layout`; with the pixel module `cutout` (an
    /// alpha-tested caster's own, which discards what its alpha test would) or none. With `coverage`
    /// (a ribbon cable's, its pixel module in `cutout`): no depth, its pixel shader's alpha added
    /// into the coverage maps' alpha ([`THIN_FORMAT`]). `ahead`: made on a thread of its own while play goes on (the hitch
    /// log counts it apart: no wait of the render thread's).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn make_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        cache: Option<&wgpu::PipelineCache>,
        module: &wgpu::ShaderModule,
        cutout: Option<&wgpu::ShaderModule>,
        buffers: &[Option<(u64, Vec<wgpu::VertexAttribute>)>],
        topology: wgpu::PrimitiveTopology,
        index32: bool,
        cull: Option<wgpu::Face>,
        coverage: bool,
        ahead: bool,
    ) -> Result<wgpu::RenderPipeline, String> {
        let add = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        // A ribbon's alpha: the most of it and what is there (a ribbon drawn on both sides, or
        // its triangles meeting at a seam, are one cable), not their sum.
        let most = wgpu::BlendComponent {
            operation: wgpu::BlendOperation::Max,
            ..add
        };
        let alpha = [Some(wgpu::ColorTargetState {
            format: THIN_FORMAT,
            blend: Some(wgpu::BlendState {
                color: add,
                alpha: most,
            }),
            write_mask: wgpu::ColorWrites::ALPHA,
        })];
        let buffers: Vec<Option<wgpu::VertexBufferLayout>> = buffers
            .iter()
            .map(|b| {
                b.as_ref().map(|(stride, a)| wgpu::VertexBufferLayout {
                    array_stride: *stride,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: a,
                })
            })
            .collect();
        let strip = matches!(
            topology,
            wgpu::PrimitiveTopology::TriangleStrip | wgpu::PrimitiveTopology::LineStrip
        );
        // The hitch log's counts (`d3d9_stream::hitch`): a caster pipeline made and its time, on whichever thread.
        crate::made_here::pipeline();
        let started = std::time::Instant::now();
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sun shadow caster"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                buffers: &buffers,
            },
            primitive: wgpu::PrimitiveState {
                topology,
                strip_index_format: strip.then_some(if index32 {
                    wgpu::IndexFormat::Uint32
                } else {
                    wgpu::IndexFormat::Uint16
                }),
                front_face: wgpu::FrontFace::Cw,
                cull_mode: cull,
                // Casters between the sun and the map's near plane are clamped to it, not cut away
                // (where the adapter can).
                unclipped_depth: !coverage
                    && device
                        .features()
                        .contains(wgpu::Features::DEPTH_CLIP_CONTROL),
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: (!coverage).then(|| wgpu::DepthStencilState {
                format: MAP_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: wgpu::DepthBiasState {
                    constant: 0,
                    slope_scale: SLOPE_BIAS,
                    clamp: 0.0,
                },
            }),
            multisample: Default::default(),
            fragment: cutout.map(|m| wgpu::FragmentState {
                module: m,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                targets: if coverage { &alpha } else { &[] },
            }),
            multiview_mask: None,
            cache,
        });
        let made = match crate::device::block_on(scope.pop()) {
            None => Ok(pipeline),
            Some(e) => Err(e.to_string()),
        };
        let took = started.elapsed();
        // Made on a thread of its own while play goes on (`ahead`), or where the render thread waits for it.
        use d3d9_stream::hitch::{self, Count};
        let (n, ns) = if ahead {
            (Count::ShadowPipelinesAhead, Count::ShadowPipelineAheadNs)
        } else {
            (Count::ShadowPipelines, Count::ShadowPipelineNs)
        };
        hitch::add(n, 1);
        hitch::add_time(ns, took);
        hitch::note(hitch::Call::ShadowPipeline, took);
        made
    }

    /// Draws the maps: the still casters' map of each cascade `redraw` names, from the casters in
    /// `cache` that touch it ([`Cascade::touches`]) and do not move ([`Instance::moving`]); then,
    /// for each cascade whose still map was drawn, that a moving caster touches, or whose map held
    /// moving casters the frame before (so a moving shadow that is gone leaves no ghost), the map
    /// the lookups read: a copy of the still map with the moving casters drawn over it.
    /// Each caster through its own pipeline with its `ModelViewProj` replaced by the map's view of
    /// its place; alpha-tested ones (cut-outs) in the [`CUTOUT_CASCADES`] (all). `headers`:
    /// the register blocks' headers. Returns the register ring's bytes, to be written before the
    /// encoder runs (with the thin casters' quads, [`thin_quads`]), and how many caster draws were recorded.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_maps(
        &mut self,
        device: &wgpu::Device,
        registers: &wgpu::BindGroupLayout,
        encoder: &mut wgpu::CommandEncoder,
        cache: &Cache<GeoKey, Draw>,
        headers: &[Vec<u8>],
        cascades: &[Cascade; CASCADES],
        redraw: [bool; CASCADES],
        far: (&Cache<GeoKey, Draw>, Option<&Cascade>),
        skinned: &[Skinned],
        depth: ShadowDepth,
    ) -> (Vec<(wgpu::Buffer, Vec<u8>)>, u32) {
        // Each cascade's still and moving casters touching it, and its ribbon cables.
        let mut lists: Vec<[MapList<'_>; 4]> = (0..CASCADES)
            .map(|_| [Vec::new(), Vec::new(), Vec::new(), Vec::new()])
            .collect();
        let thin_maps = thin_maps();
        let kept: Vec<(&Instance<Draw>, usize)> =
            cache.iter().map(|i| (i, usize::from(i.moving))).collect();
        // The cables of each cascade, and whether one moves: a cascade's coverage layer is drawn
        // again with its still map, and each frame while a cable in it moves (or moved the frame
        // before).
        let mut thin: Vec<Vec<&Instance<Draw>>> = (0..CASCADES).map(|_| Vec::new()).collect();
        let mut thin_moving = [false; CASCADES];
        for (k, c) in cascades.iter().enumerate() {
            for &(i, m) in &kept {
                // A ribbon's alpha is drawn only where cut-outs are: past them, only round cables.
                let here = i
                    .payload
                    .thin
                    .as_ref()
                    .is_some_and(|t| k < CUTOUT_CASCADES || t.rounds);
                if here && thin_maps && c.touches(i.centre, i.radius) {
                    thin[k].push(i);
                    thin_moving[k] |= m == 1;
                }
            }
        }
        let thin_redraw: [bool; CASCADES] =
            std::array::from_fn(|k| redraw[k] || thin_moving[k] || self.thin_moving[k]);
        self.thin_moving = thin_moving;
        for (k, c) in cascades.iter().enumerate() {
            for &(i, m) in &kept {
                let d = &i.payload;
                if d.thin.is_some() && thin_maps && !d.rest {
                    // A ribbon's alpha, in the cascades cut-outs are drawn into.
                    if let (true, true, Some(r)) =
                        (thin_redraw[k], k < CUTOUT_CASCADES, d.ribbon.as_ref())
                    {
                        if c.touches(i.centre, i.radius)
                            && self.pipelines[r.pipe as usize].is_some()
                        {
                            lists[k][2].push((d, i.world, [0, 0]));
                        }
                    }
                    continue;
                }
                if (m == 0 && !redraw[k])
                    || (d.cutout.is_some() && k >= CUTOUT_CASCADES)
                    // A moving cut-out (a flag, a bush in the wind) only where its shadow can be read.
                    || (m == 1
                        && d.cutout.is_some()
                        && !shadow_reaches_cascade(
                            k,
                            depth.deepest(i.centre, i.radius),
                            depth.sine,
                            cascades,
                        ))
                    || !c.touches(i.centre, i.radius)
                    || self.pipelines[d.pipe as usize].is_none()
                {
                    continue;
                }
                lists[k][m].push((d, i.world, [0, 0]));
            }
        }
        // The characters (skinned casters and faces, their poses of the frame): drawn each frame into
        // the cascades' characters' layers ([`CHAR_LAYERS`]), cleared first, where they are
        // larger than a blot ([`SKIN_MIN_TEXELS`]) and where their shadows can be read
        // ([`shadow_reaches_cascade`]: a character near the camera is not drawn again into the last
        // cascade's square); never into the still maps or their copies.
        let deepest: Vec<f64> = skinned
            .iter()
            .map(|(_, _, centre, radius)| depth.deepest(*centre, *radius))
            .collect();
        for (k, c) in cascades.iter().enumerate().take(CHAR_LAYERS) {
            for ((d, world, centre, radius), &deep) in skinned.iter().zip(&deepest) {
                if *radius >= SKIN_MIN_TEXELS * c.texel
                    && shadow_reaches_cascade(k, deep, depth.sine, cascades)
                    && c.touches(*centre, *radius)
                    && self.pipelines[d.pipe as usize].is_some()
                {
                    lists[k][3].push((d, *world, [0, 0]));
                }
            }
        }
        if !self.char_layers {
            for l in lists.iter_mut() {
                l[3].clear();
            }
        }
        self.chars_in = (0..CHAR_LAYERS)
            .filter(|&k| !lists[k][3].is_empty())
            .fold(0, |m, k| m | (1 << k));
        let live: [bool; CASCADES] = std::array::from_fn(|k| {
            redraw[k] || !lists[k][1].is_empty() || self.live_moving[k] || self.drawn[k].is_none()
        });
        self.live_moving = std::array::from_fn(|k| !lists[k][1].is_empty());
        // The cables' quads (their depth, width and a round cable's coverage).
        let mut writes = Vec::new();
        let mut quads: Vec<[f32; 5]> = Vec::new();
        let mut thin_ranges: [std::ops::Range<u32>; CASCADES] = std::array::from_fn(|_| 0..0);
        for k in 0..CASCADES {
            if thin_redraw[k] {
                let from = quads.len();
                for i in &thin[k] {
                    let t = i.payload.thin.as_ref().expect("listed as thin");
                    thin_quads(
                        &cascades[k],
                        &i.world,
                        &t.strands,
                        k < CUTOUT_CASCADES,
                        &mut quads,
                    );
                }
                thin_ranges[k] = from as u32..quads.len() as u32;
                self.thin_in[k] = !thin_ranges[k].is_empty();
            }
        }
        // The far map: a redraw started (`far.1`) or on its way goes on with this frame's slice of
        // its casters ([`far_slice`]) into the back map: those that cast as solid, cut-outs too (the
        // LOD blocks), cables left out (a cable is not a texel there); a moving one from its latest
        // place (its old ones are let go at once, as the device pairs its moves).
        let (far_cache, far_start) = far;
        self.far_fade = (self.far_fade + 1).min(FAR_FADE_FRAMES);
        if let Some(c) = far_start {
            // (Drawn over the map before: its blend ends.)
            self.far_back = Some((*c, 0));
            self.far_old = None;
        }
        let mut far_list: MapList<'_> = Vec::new();
        if let Some((c, slice)) = self.far_back {
            for (k, i) in far_cache.iter_keyed() {
                let d = &i.payload;
                if far_slice(k) != slice
                    || (d.thin.is_some() && !d.rest)
                    || !c.touches(i.centre, i.radius)
                    || self.pipelines[d.pipe as usize].is_none()
                {
                    continue;
                }
                far_list.push((d, i.world, [0, 0]));
            }
        }
        let any_lists = lists.iter().flatten().any(|l| !l.is_empty());
        if quads.is_empty() && !any_lists && !live.iter().any(|&l| l) && self.far_back.is_none() {
            return (writes, 0);
        }
        // The ring: every header once, then each caster's float constants for each map it is
        // drawn into (its matrix in place), and a cut-out's pixel constants.
        let mut bytes = Vec::new();
        let mut header_at = Vec::with_capacity(headers.len());
        for h in headers {
            debug_assert_eq!(h.len(), wgsl_header_size());
            header_at.push(bytes.len() as u32);
            bytes.extend_from_slice(h);
            bytes.resize(bytes.len().div_ceil(ALIGN) * ALIGN, 0);
        }
        let far_cascade = self.far_back.map(|(c, _)| c);
        let mut groups: Vec<(&Cascade, &mut [MapList<'_>])> = cascades
            .iter()
            .zip(lists.iter_mut().map(|a| &mut a[..]))
            .collect();
        if let Some(c) = &far_cascade {
            groups.push((c, std::slice::from_mut(&mut far_list)));
        }
        for (c, all) in groups {
            for (n, list) in all.iter_mut().enumerate() {
                for (d, world, at) in list.iter_mut() {
                    let vs = bytes.len();
                    bytes.extend_from_slice(&d.consts);
                    let m0 = vs + 16 * d.mvp as usize;
                    for (r, row) in c.world_to_light(world).iter().enumerate() {
                        for (j, v) in row.iter().enumerate() {
                            let o = m0 + 16 * r + 4 * j;
                            bytes[o..o + 4].copy_from_slice(&v.to_le_bytes());
                        }
                    }
                    bytes.resize(bytes.len().div_ceil(ALIGN) * ALIGN, 0);
                    let mut ps = vs;
                    if let Some(cut) = &d.cutout {
                        ps = bytes.len();
                        bytes.extend_from_slice(&cut.consts);
                        bytes.resize(bytes.len().div_ceil(ALIGN) * ALIGN, 0);
                    }
                    *at = [vs as u32, ps as u32];
                }
                // Fewer pipeline changes.
                if n == 2 {
                    list.sort_by_key(|(d, _, _)| d.ribbon.as_ref().map_or(0, |r| r.pipe));
                } else {
                    list.sort_by_key(|(d, _, _)| d.pipe);
                }
            }
        }
        // The floats' binding reads a whole register file past its offset.
        let need = (bytes.len() + wgsl::CONSTS_SIZE as usize) as u64;
        if !matches!(&self.ring, Some((_, _, cap)) if *cap >= need) {
            let cap = need.next_power_of_two().max(1 << 20);
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("sun shadow registers"),
                size: cap,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("sun shadow registers"),
                layout: registers,
                entries: &[0u32, 1, 2, 3].map(|binding| wgpu::BindGroupEntry {
                    binding,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &buffer,
                        offset: 0,
                        size: std::num::NonZeroU64::new(if binding < 2 {
                            wgsl::REGS_C_OFFSET
                        } else {
                            wgsl::CONSTS_SIZE
                        }),
                    }),
                }),
            });
            self.ring = Some((buffer, group, cap));
        }
        let (buffer, group, _) = self.ring.as_ref().expect("made above");
        let mut drawn = 0;
        let pipelines = &self.pipelines;
        // A list's draws: through each one's depth pipeline, or a ribbon's coverage pipeline
        // (`ribbons`) with its own pixel block header.
        let mut encode =
            |pass: &mut wgpu::RenderPass<'_>, list: &[(&Draw, World, [u32; 2])], ribbons: bool| {
                let mut last_pipe = u32::MAX;
                for &(d, _, [vs, ps]) in list {
                    let ribbon = d.ribbon.as_ref().filter(|_| ribbons);
                    let (pipe, ribbon_header) = match ribbon {
                        Some(r) => (r.pipe, Some(r.header)),
                        None => (d.pipe, None),
                    };
                    if pipe != last_pipe {
                        let p = pipelines[pipe as usize].as_ref().expect("listed with one");
                        pass.set_pipeline(p);
                        last_pipe = pipe;
                    }
                    let h = header_at[d.header as usize];
                    let ph = match ribbon_header {
                        Some(r) => header_at[r as usize],
                        None => d
                            .cutout
                            .as_ref()
                            .map_or(h, |c| header_at[c.header as usize]),
                    };
                    pass.set_bind_group(0, group, &[h, ph, vs, ps]);
                    if let Some(cut) = &d.cutout {
                        pass.set_bind_group(1, &cut.textures, &[]);
                        pass.set_bind_group(2, &cut.empty, &[]);
                    }
                    for (slot, s) in d.streams.iter().enumerate() {
                        if let Some((b, offset, _)) = s {
                            pass.set_vertex_buffer(slot as u32, b.buffer.slice(*offset..));
                        }
                    }
                    // A ribbon among other pieces: its ribbons' triangles alone.
                    if let Some((l, base)) = ribbon.and_then(|r| r.list.as_ref()) {
                        pass.set_index_buffer(l.buf.buffer.slice(..), wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(0..l.count, *base, 0..1);
                        drawn += 1;
                        continue;
                    }
                    match &d.index {
                        Some((b, _)) => {
                            pass.set_index_buffer(
                                b.buffer.slice(..),
                                if b.index32 {
                                    wgpu::IndexFormat::Uint32
                                } else {
                                    wgpu::IndexFormat::Uint16
                                },
                            );
                            pass.draw_indexed(d.start..d.start + d.count, d.base_vertex, 0..1);
                        }
                        None => pass.draw(d.start..d.start + d.count, 0..1),
                    }
                    drawn += 1;
                }
            };
        let depth_pass = |encoder: &mut wgpu::CommandEncoder,
                          view: &wgpu::TextureView,
                          clear: bool|
         -> wgpu::RenderPass<'static> {
            encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("sun shadow map"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view,
                        depth_ops: Some(wgpu::Operations {
                            load: if clear {
                                wgpu::LoadOp::Clear(1.0)
                            } else {
                                wgpu::LoadOp::Load
                            },
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
                .forget_lifetime()
        };
        for k in 0..CASCADES {
            if redraw[k] {
                let mut pass = depth_pass(encoder, &self.static_views[k], true);
                encode(&mut pass, &lists[k][0], false);
                drop(pass);
                self.drawn[k] = Some(cascades[k]);
            }
            if live[k] {
                let layer = |t| wgpu::TexelCopyTextureInfo {
                    texture: t,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: k as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                };
                encoder.copy_texture_to_texture(
                    layer(&self.statics),
                    layer(&self.live),
                    wgpu::Extent3d {
                        width: SIZE,
                        height: SIZE,
                        depth_or_array_layers: 1,
                    },
                );
                if !lists[k][1].is_empty() {
                    let mut pass = depth_pass(encoder, &self.maps[k], false);
                    encode(&mut pass, &lists[k][1], false);
                }
            }
            // The characters' layer: cleared and drawn with this frame's characters (a layer with
            // none is not read: `chars_in`).
            if k < CHAR_LAYERS && !lists[k][3].is_empty() {
                let mut pass = depth_pass(encoder, &self.maps[CASCADES + k], true);
                encode(&mut pass, &lists[k][3], false);
            }
        }
        if let Some((c, slice)) = self.far_back {
            let back = &self.far_views[1 - self.far_front];
            let mut pass = depth_pass(encoder, back, slice == 0);
            encode(&mut pass, &far_list, false);
            drop(pass);
            if slice + 1 < FAR_SLICES {
                self.far_back = Some((c, slice + 1));
            } else {
                self.far_front = 1 - self.far_front;
                self.far_back = None;
                self.far_old = self.far_drawn;
                self.far_fade = 0;
                self.far_drawn = Some(c);
                self.far_draws += 1;
            }
        }
        // The coverage layers: the cables' quads, then the ribbons' alpha added over them.
        if !quads.is_empty() {
            let need = (quads.len() * 20) as u64;
            if !matches!(&self.thin_quads, Some(b) if b.size() >= need) {
                self.thin_quads = Some(device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("sun shadow thin casters"),
                    size: need.next_power_of_two().max(1 << 16),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
            }
            // Made on a thread of its own at the device's start (long there in play); here only
            // when that thread has not answered by now, or there is none.
            if self.thin_pipe.is_none() {
                self.thin_pipe = Some(thin_pipeline(device, None));
            }
            let pipe = self.thin_pipe.as_ref().expect("made above");
            let quad_buffer = self.thin_quads.as_ref().expect("made above");
            for (k, (view, range)) in self.thin_views.iter().zip(&thin_ranges).enumerate() {
                if range.is_empty() {
                    continue;
                }
                let mut pass = encoder
                    .begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("sun shadow thin casters"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    })
                    .forget_lifetime();
                pass.set_pipeline(pipe);
                pass.set_vertex_buffer(0, quad_buffer.slice(..));
                pass.draw(range.clone(), 0..1);
                encode(&mut pass, &lists[k][2], true);
            }
            writes.push((
                quad_buffer.clone(),
                quads
                    .iter()
                    .flatten()
                    .flat_map(|v| v.to_le_bytes())
                    .collect(),
            ));
        }
        writes.push((buffer.clone(), bytes));
        (writes, drawn)
    }

    /// The lighting variants' bind group 3, with the front far map.
    pub(crate) fn light_group(&self) -> &wgpu::BindGroup {
        &self.light_groups[self.far_front]
    }

    /// What the lookups read of the far maps: the front one's place (none: not drawn), and the one
    /// before's with how far the front one is blended in over it, while it is.
    pub(crate) fn far_lookup(&self) -> (Option<&Cascade>, Option<(&Cascade, f32)>) {
        let old = self
            .far_old
            .as_ref()
            .filter(|_| self.far_fade < FAR_FADE_FRAMES)
            .map(|o| (o, self.far_fade as f32 / FAR_FADE_FRAMES as f32));
        (self.far_drawn.as_ref(), old)
    }

    /// The far maps forgotten (a new world): none drawn, none on its way.
    pub(crate) fn forget_far(&mut self) {
        self.far_drawn = None;
        self.far_back = None;
        self.far_old = None;
    }

    /// The casters' pipelines (tests: the same after every switch once each was made).
    pub(crate) fn pipelines_made(&self) -> usize {
        self.pipelines.len()
    }

    /// The step's uniform buffer.
    pub(crate) fn uniforms(&self) -> wgpu::Buffer {
        self.uniforms.clone()
    }

    /// Records the debug step: the scene's colour darkened where the maps say the sun is blocked.
    pub(crate) fn encode_step(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        t: &Targets<'_>,
    ) {
        let ms = t.samples > 1;
        let key = (ms, t.colour_format, t.samples);
        if !self.apply.iter().any(|(k, _, _)| *k == key) {
            let mut entries = vec![
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: ms,
                    },
                    count: None,
                },
            ];
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                },
                count: None,
            });
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                count: None,
            });
            entries.extend(thin_entries(4, wgpu::ShaderStages::FRAGMENT));
            entries.push(far_entry(6, wgpu::ShaderStages::FRAGMENT));
            entries.push(far_entry(7, wgpu::ShaderStages::FRAGMENT));
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("sun shadow step"),
                entries: &entries,
            });
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("sun shadow step"),
                source: wgpu::ShaderSource::Wgsl(step_shader(ms).into()),
            });
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("sun shadow step"),
                layout: Some(&pl),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState {
                    count: t.samples,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    // The scene's colour times the source; its alpha kept (the cascades view
                    // replaces it).
                    targets: &[Some(wgpu::ColorTargetState {
                        format: t.colour_format,
                        blend: (view() == 0).then_some(wgpu::BlendState {
                            color: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::Dst,
                                dst_factor: wgpu::BlendFactor::Zero,
                                operation: wgpu::BlendOperation::Add,
                            },
                            alpha: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::Zero,
                                dst_factor: wgpu::BlendFactor::One,
                                operation: wgpu::BlendOperation::Add,
                            },
                        }),
                        write_mask: wgpu::ColorWrites::COLOR,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });
            self.apply.push((key, layout, pipeline));
        }
        let (_, layout, pipeline) = self.apply.iter().find(|(k, _, _)| *k == key).expect("made");
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(t.depth),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&self.array),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.compare),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&self.thin_array),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&self.linear),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(&self.far_views[self.far_front]),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::TextureView(
                        &self.far_views[1 - self.far_front],
                    ),
                },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sun shadow step"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: t.colour,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
}

use crate::sm::wgsl;

/// The size of a vertex block's header (`Regs` up to `c`).
pub(crate) fn wgsl_header_size() -> usize {
    wgsl::REGS_C_OFFSET as usize
}

/// The first register of `ModelViewProj` in a vertex shader's constant table, when it has one of
/// four registers and no skinning matrices (`SkinModelViewProj`, `Bones`).
pub fn model_view_proj(p: &crate::sm::Program) -> Option<u32> {
    let skinned = p
        .constants
        .iter()
        .any(|c| c.name.starts_with("Skin") || c.name.starts_with("Bones"));
    if skinned {
        return None;
    }
    p.constants
        .iter()
        .find(|c| c.name == "ModelViewProj" && c.set == 2 && c.count == 4)
        .map(|c| u32::from(c.index))
}

/// A skinned vertex shader's registers (the game's SKIN and skinned SLS families: their constant
/// tables name `SkinModelViewProj`, 4 registers, and `Bones`): the clip matrix's first register,
/// and the bone palette's first register and length. Its position is, read from the game's own
/// shaders (SKIN2001, SLS2003, SKIN2009, SLS2088 of package 010): `p = sum_k w_k (Bones[3 i_k]
/// rows . v)` over four influences, `i = BLENDINDICES.zyxw x 765.01` (a byte times 3: a bone's
/// three rows), `w = (BLENDWEIGHT.x, .y, .z, 1 - their sum)`, then `SkinModelViewProj . p`. The
/// shadow pass runs that very shader with the bones as the draw set them and the sun's matrix at
/// `SkinModelViewProj`, so the skinning is the game's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skin {
    pub mvp: u32,
    pub bones: u32,
    pub count: u32,
}

/// The skinned registers of a vertex shader ([`Skin`]); none for a rigid one.
pub fn skin_model_view_proj(p: &crate::sm::Program) -> Option<Skin> {
    let find = |name: &str| {
        p.constants
            .iter()
            .find(|c| c.name == name && c.set == 2)
            .map(|c| (u32::from(c.index), u32::from(c.count)))
    };
    let (mvp, n) = find("SkinModelViewProj")?;
    let (bones, count) = find("Bones")?;
    (n == 4 && count >= 3).then_some(Skin { mvp, bones, count })
}

/// Characters (skinned casters, [`skin_model_view_proj`]) cast into the maps and the game's own
/// projected actor shadows are left out of the lit variants ([`enable_characters`]); on by
/// default with the sun shadows.
static CHARACTERS: AtomicU8 = AtomicU8::new(1);

/// Turns the characters' shadows on or off for devices made from now on (the host, from
/// `bSunShadowsCharacters`).
pub fn enable_characters(on: bool) {
    CHARACTERS.store(u8::from(on), Ordering::Relaxed);
}

/// Whether devices made now cast characters ([`enable_characters`]).
pub fn characters() -> bool {
    CHARACTERS.load(Ordering::Relaxed) != 0
}

/// A test's choice of [`casters_ahead`] (0: none, the run's; 1 off; 2 on).
static AHEAD_FOR_TESTS: AtomicU8 = AtomicU8::new(0);

static CASTER_DELAY_MS: AtomicU64 = AtomicU64::new(0);

/// Tests: each caster pipeline made on a thread of its own from now on waits `ms` on its thread
/// first, as a slow compile would (0: none).
#[doc(hidden)]
pub fn caster_delay_for_tests(ms: u64) {
    CASTER_DELAY_MS.store(ms, Ordering::Relaxed);
}

/// [`caster_delay_for_tests`]'s wait, if any.
pub(crate) fn caster_delay() -> Option<std::time::Duration> {
    let ms = CASTER_DELAY_MS.load(Ordering::Relaxed);
    (ms != 0).then(|| std::time::Duration::from_millis(ms))
}

/// Tests: still casters' pipelines made ahead or not for devices made from now on, whatever the run says (`None`:
/// the run's choice again).
#[doc(hidden)]
pub fn casters_ahead_for_tests(on: Option<bool>) {
    AHEAD_FOR_TESTS.store(on.map_or(0, |on| 1 + u8::from(on)), Ordering::Relaxed);
}

/// Whether devices made now make a still caster's depth-only pipeline on a thread of its own the first time its
/// shader, declaration and layout are seen, as a character's already is (`NV_SUN_CASTERS_AHEAD=1`): the render thread
/// does not stop for the driver's compile (several ms each when the driver has not made it before; a turn into a new
/// area brings many at once), and the caster casts from the frame its pipeline is there (its maps are drawn again
/// then, as for any caster that comes). Off: made on the render thread when first seen, casting in that frame.
pub fn casters_ahead() -> bool {
    match AHEAD_FOR_TESTS.load(Ordering::Relaxed) {
        0 => std::env::var("NV_SUN_CASTERS_AHEAD").is_ok_and(|v| v.trim() == "1"),
        n => n == 2,
    }
}

/// A skinned caster this small in a map (radius in texels) is left out of it: its shadow is a
/// blot of a texel or two.
pub const SKIN_MIN_TEXELS: f64 = 2.0;

/// The least a character's own lit draw may be further from the sun (game units) than the
/// characters' layer says before it is in a character's shadow ([`skin_allowance`] sizes it a
/// frame): the layer holds the pose of the frame before (the maps are drawn at a frame's scene
/// clear from the frame before's draws), so a character moving away from the sun would otherwise
/// shade its own sunlit side; limbs swing faster than the body moves. A closed body drawn with
/// culling also leaves only its side away from the sun in the layer.
pub const SKIN_RECEIVER_BIAS: f64 = 12.0;
/// The most it allows (game units): a step past [`MOVE_REACH`] is no step, and a sun this flat
/// ([`SKIN_FLAT_SUN`]) and lower counts as this flat.
pub const SKIN_ALLOW_MAX: f64 = 96.0;
pub const SKIN_FLAT_SUN: f64 = 0.2;

/// The characters' allowance for a frame: the largest step a character took since the frame before
/// (`step`, game units, along the ground) as it lies along the sun's rays (over the horizontal part
/// `flat` of the unit vector toward the sun: a high sun stretches it), at least
/// [`SKIN_RECEIVER_BIAS`] (limbs swing faster than the body moves), at most [`SKIN_ALLOW_MAX`].
pub fn skin_allowance(step: f64, flat: f64) -> f64 {
    (step / flat.max(SKIN_FLAT_SUN)).clamp(SKIN_RECEIVER_BIAS, SKIN_ALLOW_MAX)
}

/// The characters' layers: one for each cascade, after the cascades' own in the maps the lookups
/// read, cleared and drawn each frame there are characters (a character casts as far as the
/// cascades reach).
pub const CHAR_LAYERS: usize = CASCADES;
// The last characters' layer fades out with the visibility's fade into the far map (the lookup's
// `sl_chars_cover`): that holds only while the last layer is the last cascade's.
const _: () = assert!(CHAR_LAYERS == CASCADES);

/// Where in the camera's view depth a caster's shadow can fall (the camera's place, the unit axis
/// ahead, and the sine of the sun's height): for which cascades a character or a moving cut-out is
/// drawn into ([`shadow_reaches_cascade`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShadowDepth {
    pub position: [f64; 3],
    pub ahead: [f64; 3],
    pub sine: f64,
}

impl ShadowDepth {
    /// The deepest view depth the shadow of a caster at world sphere (`centre`, `radius`) can fall
    /// at: its far side, and as far again as its top throws a shadow along the sun's rays, its top
    /// counted a diameter over its lowest point and that point as much as [`SHADOW_REACH`] over the
    /// ground the shadow falls on (a character on a roof or a cliff edge, a creature flying, a flag
    /// on a pole: review of #843; where the caster stands is not known here).
    pub fn deepest(&self, centre: [f64; 3], radius: f64) -> f64 {
        let d: [f64; 3] = std::array::from_fn(|k| centre[k] - self.position[k]);
        let height = 2.0 * radius + SHADOW_REACH;
        dot3(self.ahead, d) + radius + height / self.sine.max(f64::from(MIN_SUN_HEIGHT))
    }
}

/// Whether a shadow no deeper than view depth `deepest` can be read from cascade `k`'s maps, with
/// the sun's height's sine `sine`: the first always; any other from where the cascade before it
/// starts to blend into it (its far end less [`BLEND`] of its depth range), less the lookups'
/// reach of four of `k`'s texels (the characters' cover taps that far round a point), which
/// stretch along the ground by 1 / sine (at least [`MIN_SUN_HEIGHT`]). Nearer shadows are read
/// from the cascades before it alone, so the caster is left out of `k`'s characters' layer or
/// moving copy.
pub fn shadow_reaches_cascade(
    k: usize,
    deepest: f64,
    sine: f64,
    cascades: &[Cascade; CASCADES],
) -> bool {
    if k == 0 {
        return true;
    }
    let before = &cascades[k - 1];
    let band = f64::from(BLEND) * f64::from(before.far - before.near);
    let margin = 4.0 * cascades[k].texel / sine.max(f64::from(MIN_SUN_HEIGHT));
    deepest >= f64::from(before.far) - band - margin
}

/// One bone's share of a skinned geometry: the bone's register offset from `Bones` (a byte of
/// `BLENDINDICES` times 3) and the bind-pose sphere of the vertices it moves.
pub type BoneSphere = (u32, [f64; 3], f64);

/// The bind-pose spheres of a skinned geometry's bones ([`BoneSphere`]) from its vertices: each
/// one's position, its four bone bytes and their weights in the same order (a vertex counts for
/// a bone only where its weight is above 0: a palette entry the geometry never uses holds what
/// another draw left there). None without a vertex.
pub fn skin_spheres(vertices: &[([f32; 3], [u8; 4], [f32; 4])]) -> Option<Vec<BoneSphere>> {
    if vertices.is_empty() {
        return None;
    }
    let counts = |w: f32| w > 0.0 || !w.is_finite();
    // Each bone's box, then the farthest of its vertices from the box's middle.
    let mut lo = [[f64::INFINITY; 3]; 256];
    let mut hi = [[f64::NEG_INFINITY; 3]; 256];
    for (p, idx, w) in vertices {
        for k in 0..4 {
            if counts(w[k]) {
                let b = usize::from(idx[k]);
                for c in 0..3 {
                    lo[b][c] = lo[b][c].min(f64::from(p[c]));
                    hi[b][c] = hi[b][c].max(f64::from(p[c]));
                }
            }
        }
    }
    let mid: Vec<[f64; 3]> = (0..256)
        .map(|b| std::array::from_fn(|c| (lo[b][c] + hi[b][c]) / 2.0))
        .collect();
    let mut r2 = [f64::NEG_INFINITY; 256];
    for (p, idx, w) in vertices {
        for k in 0..4 {
            if counts(w[k]) {
                let b = usize::from(idx[k]);
                let d: [f64; 3] = std::array::from_fn(|c| f64::from(p[c]) - mid[b][c]);
                r2[b] = r2[b].max(dot3(d, d));
            }
        }
    }
    Some(
        (0..256)
            .filter(|&b| r2[b] >= 0.0 && mid[b].iter().all(|v| v.is_finite()))
            .map(|b| (3 * b as u32, mid[b], r2[b].sqrt()))
            .collect(),
    )
}

/// The sphere (in the space the bones put the vertices in, which `SkinModelViewProj` takes to
/// clip space) of a skinned geometry posed by the bone rows in `consts` (the draw's float
/// registers) from register `bones` on, `count` of them: each bone's sphere moved by its rows and
/// grown by its largest scale, and one sphere round them all (a vertex is a weighted mean of its
/// bones' places, so it lies within). None when a bone is outside the palette or not finite.
pub fn skin_bounds(
    spheres: &[BoneSphere],
    consts: &[u8],
    bones: u32,
    count: u32,
) -> Option<([f64; 3], f64)> {
    let reg = |r: u32, j: usize| -> Option<f64> {
        let o = 16 * r as usize + 4 * j;
        let b = consts.get(o..o + 4)?;
        Some(f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]])))
    };
    let mut placed = Vec::with_capacity(spheres.len());
    for &(offset, c, r) in spheres {
        if offset + 3 > count {
            return None;
        }
        let mut m = [[0.0f64; 4]; 3];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                *v = reg(bones + offset + i as u32, j)?;
            }
        }
        let w: World = m;
        let centre = place_point(&w, c);
        let radius = r * stretch(&w);
        if !(centre.iter().all(|v| v.is_finite()) && radius.is_finite()) {
            return None;
        }
        placed.push((centre, radius));
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for &(c, r) in &placed {
        for k in 0..3 {
            lo[k] = lo[k].min(c[k] - r);
            hi[k] = hi[k].max(c[k] + r);
        }
    }
    if placed.is_empty() {
        return None;
    }
    let mid: [f64; 3] = std::array::from_fn(|k| (lo[k] + hi[k]) / 2.0);
    let radius = placed
        .iter()
        .map(|&(c, r)| {
            let d = [c[0] - mid[0], c[1] - mid[1], c[2] - mid[2]];
            dot3(d, d).sqrt() + r
        })
        .fold(0.0, f64::max);
    Some((mid, radius))
}

#[cfg(test)]
mod tests;
