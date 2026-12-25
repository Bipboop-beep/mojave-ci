//! Tests for `sun_shadow`.

use super::*;

fn view() -> scene_light::Params {
    let r = (37.5f32).to_radians().tan();
    let t = r * 9.0 / 16.0;
    scene_light::Params {
        near: 10.0,
        far: 350_000.0,
        left: -r,
        right: r,
        bottom: -t,
        top: t,
        sun: [0.0, 1.0, 0.0],
        shadow: 0.8,
        strength: scene_light::STRENGTH,
    }
}

fn game() -> scene_light::GameView {
    scene_light::GameView {
        frustum: [-0.77, 0.77, 0.43, -0.43, 10.0, 350_000.0],
        ortho: false,
        rotate: [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        position: [-70_000.0, 2_000.0, 8_000.0],
        to_sun: Some([0.3, 0.2, 0.9]),
        sun_colour: [1.0, 0.9, 0.8],
        interior: false,
        world: 0,
    }
}

/// The maps look along the light the lit shaders use (the game view's `to_sun`, the way toward
/// the sun light), at the traced 17:30 direction: from the west, north and 11 degrees up.
#[test]
#[allow(clippy::needless_range_loop)]
fn the_maps_look_along_the_lights_own_direction() {
    let light = [-0.9644f32, 0.1869, 0.1869];
    let g = scene_light::GameView {
        to_sun: Some(light),
        ..game()
    };
    let f = Frame::from_game(&g).unwrap();
    let len = light.iter().map(|v| v * v).sum::<f32>().sqrt();
    for k in 0..3 {
        assert!(
            (f.to_sun[k] - light[k] / len).abs() < 1e-6,
            "{:?}",
            f.to_sun
        );
    }
    let b = basis(wide(f.to_sun));
    for k in 0..3 {
        assert!((b[2][k] + f64::from(f.to_sun[k])).abs() < 1e-6, "{b:?}");
    }
    let mut keep = SunKeep::default();
    keep.take(f.to_sun);
    let kept = keep.direction(f.to_sun);
    for k in 0..3 {
        assert!((kept[k] - f64::from(f.to_sun[k])).abs() < 1e-6, "{kept:?}");
    }
}

fn frustum() -> [f32; 4] {
    let v = view();
    [v.left, v.right, v.bottom, v.top]
}

#[test]
fn the_splits_blend_log_and_even() {
    let s = splits(10.0, 8000.0);
    assert_eq!(s[0], 10.0);
    assert_eq!(s[CASCADES], 8000.0);
    for i in 1..CASCADES {
        let t = i as f32 / CASCADES as f32;
        let log = 10.0 * 800f32.powf(t);
        let even = 10.0 + 7990.0 * t;
        assert!((s[i] - (0.75 * log + 0.25 * even)).abs() < 0.01, "{s:?}");
        assert!(s[i] > s[i - 1]);
    }
    // Nearer than even, farther than logarithmic.
    assert!(s[1] < 10.0 + 7990.0 / 3.0 && s[1] > 10.0 * 800f32.powf(1.0 / 3.0));
}

#[test]
fn the_slice_sphere_holds_the_slice_and_is_least_on_its_axis() {
    let f = frustum();
    for (zn, zf) in [(10.0, 700.0), (700.0, 2000.0), (2000.0, 8000.0)] {
        let (c, r) = slice_sphere(f, zn, zf);
        for z in [zn, zf] {
            for (x, y) in [(f[0], f[2]), (f[1], f[2]), (f[0], f[3]), (f[1], f[3])] {
                let p = [f64::from(x * z), f64::from(y * z), f64::from(z)];
                let d =
                    ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt();
                assert!(d <= r * (1.0 + 1e-6), "{zn} {zf}: corner {d} > {r}");
            }
        }
        // Moving the centre along the axis makes the bound larger.
        for dz in [-5.0, 5.0] {
            let c2 = [c[0], c[1], c[2] + dz];
            let worst = [zn, zf]
                .iter()
                .flat_map(|&z| {
                    [(f[0], f[2]), (f[1], f[3])].map(|(x, y)| {
                        let p = [f64::from(x * z), f64::from(y * z), f64::from(z)];
                        ((p[0] - c2[0]).powi(2) + (p[1] - c2[1]).powi(2) + (p[2] - c2[2]).powi(2))
                            .sqrt()
                    })
                })
                .fold(0.0, f64::max);
            assert!(worst >= r - 1e-6 || c[2] + dz < f64::from(zn) || c[2] + dz > f64::from(zf));
        }
    }
}

#[test]
fn the_basis_is_left_handed_as_the_camera_and_looks_from_the_sun() {
    for to_sun in [
        [0.3, 0.2, 0.9],
        [0.0, 0.0, 1.0],
        [0.0, 0.99, 0.1],
        [-0.8, 0.1, 0.2],
    ] {
        let b = basis(normalize(to_sun));
        for i in 0..3 {
            assert!((dot3(b[i], b[i]) - 1.0).abs() < 1e-9);
            for j in 0..i {
                assert!(dot3(b[i], b[j]).abs() < 1e-9);
            }
        }
        assert!((dot3(cross(b[0], b[1]), b[2]) + 1.0).abs() < 1e-9);
        // z points away from the sun.
        assert!(dot3(b[2], normalize(to_sun)) < -0.999);
    }
}

/// The world point the tests' maps count their steps from (as a device's map keeps one between
/// turns of the sun): not the origin, so the anchor's part in the sums is tested too.
const TEST_ANCHOR: [f64; 3] = [1234.5, -678.25, 91.0];

fn cascades_of(f: &Frame, b: [[f64; 3]; 3]) -> Vec<Cascade> {
    let s = splits(view().near, FAR);
    (0..CASCADES)
        .map(|i| {
            let p = wide(f.position);
            place(
                i,
                frustum(),
                s[i],
                s[i + 1],
                f.axes(),
                p,
                b,
                Some(TEST_ANCHOR),
            )
        })
        .collect()
}

#[test]
fn a_world_point_lands_where_the_sun_sees_it() {
    let f = Frame::from_game(&game()).unwrap();
    let b = basis(wide(f.to_sun));
    for c in cascades_of(&f, b) {
        // Two points on one sun ray land on one texel, the one nearer the sun nearer in depth.
        let p_view = [30.0, -20.0, f64::from(c.near + 5.0)];
        let p = apply(&c.view_to_light, p_view);
        let sun = wide(f.to_sun);
        // The same point 100 units toward the sun, in view space.
        let a = f.axes();
        let toward: [f64; 3] = std::array::from_fn(|v| 100.0 * dot3(a[v], sun));
        let q_view = [
            p_view[0] + toward[0],
            p_view[1] + toward[1],
            p_view[2] + toward[2],
        ];
        let q = apply(&c.view_to_light, q_view);
        assert!(
            (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9,
            "{p:?} {q:?}"
        );
        assert!(q[2] < p[2]);
        assert!((p[2] - q[2] - 100.0 / (2.0 * DEPTH_RANGE)).abs() < 1e-9);
        // In the map (the slice's points fall inside it).
        assert!(p[0].abs() < 1.0 && p[1].abs() < 1.0 && (0.0..1.0).contains(&p[2]));
        // A texel is 2 / size of clip space, `texel` units of the world.
        let along: [f64; 3] = std::array::from_fn(|v| c.texel * dot3(a[v], b[0]));
        let r = apply(
            &c.view_to_light,
            [
                p_view[0] + along[0],
                p_view[1] + along[1],
                p_view[2] + along[2],
            ],
        );
        assert!(((r[0] - p[0]) - 2.0 / f64::from(c.size)).abs() < 1e-9);
    }
}

#[test]
#[allow(clippy::needless_range_loop)]
fn the_centre_moves_in_whole_texel_steps_and_holds_still_between_them() {
    let mut g = game();
    let f0 = Frame::from_game(&g).unwrap();
    let b = basis(wide(f0.to_sun));
    let c0 = cascades_of(&f0, b);
    // The snapped centre is within half a step of the slice's own centre (in the sun's space):
    // the map covers the slice, it is only rounded to whole steps.
    for (i, c) in c0.iter().enumerate() {
        let (centre_view, _) = slice_sphere(frustum(), c.near, c.far);
        let axes = f0.axes();
        let world: [f64; 3] = std::array::from_fn(|k| {
            f64::from(f0.position[k])
                + axes[0][k] * centre_view[0]
                + axes[1][k] * centre_view[1]
                + axes[2][k] * centre_view[2]
        });
        for k in 0..3 {
            let off = dot3(b[k], world) - c.plane(k);
            assert!(
                off.abs() <= c.step / 2.0 + 1e-6,
                "cascade {i} axis {k}: {off}"
            );
        }
    }
    // A small step of the camera: the same snapped centre, so each map is still good.
    g.position[0] += 0.3;
    let f1 = Frame::from_game(&g).unwrap();
    let c1 = cascades_of(&f1, b);
    for (a, z) in c0.iter().zip(&c1) {
        assert!(still_good(Some(a), z, false), "{a:?} {z:?}");
        // A world point lands on the same map spot as before (the map did not move).
        let p_world = [-69_000.0, 2_500.0, 7_990.0];
        let to_view = |f: &Frame, p: [f64; 3]| {
            let a = f.axes();
            let d: [f64; 3] = std::array::from_fn(|k| p[k] - f64::from(f.position[k]));
            [dot3(a[0], d), dot3(a[1], d), dot3(a[2], d)]
        };
        let pa = apply(&a.view_to_light, to_view(&f0, p_world));
        let pz = apply(&z.view_to_light, to_view(&f1, p_world));
        for k in 0..3 {
            assert!((pa[k] - pz[k]).abs() < 1e-6, "{pa:?} {pz:?}");
        }
    }
    // A long step: the centre moves by whole steps; the map's texels stay on the same grid
    // (a world point's texel position changes by a whole number of texels).
    g.position[0] += 900.0;
    let f2 = Frame::from_game(&g).unwrap();
    let c2 = cascades_of(&f2, b);
    assert!(!still_good(Some(&c0[0]), &c2[0], false));
    for (a, z) in c0.iter().zip(&c2) {
        let p_world = [-69_400.0, 2_100.0, 8_000.0];
        let to_view = |f: &Frame, p: [f64; 3]| {
            let a = f.axes();
            let d: [f64; 3] = std::array::from_fn(|k| p[k] - f64::from(f.position[k]));
            [dot3(a[0], d), dot3(a[1], d), dot3(a[2], d)]
        };
        let pa = apply(&a.view_to_light, to_view(&f0, p_world));
        let pz = apply(&z.view_to_light, to_view(&f2, p_world));
        for k in 0..2 {
            let texels = (pa[k] - pz[k]) * f64::from(a.size) / 2.0;
            assert!((texels - texels.round()).abs() < 1e-4, "{texels}");
            assert!(
                ((texels.round() / GRID_TEXELS) - (texels.round() / GRID_TEXELS).round()).abs()
                    < 1e-9
            );
        }
    }
    // The sun turned: every map is drawn again.
    assert!(!still_good(Some(&c0[0]), &c0[0], true));
    assert!(!still_good(None, &c0[0], false));
}

#[test]
fn the_cascades_size_does_not_change_as_the_camera_turns() {
    let mut g = game();
    let f0 = Frame::from_game(&g).unwrap();
    let b = basis(wide(f0.to_sun));
    let c0 = cascades_of(&f0, b);
    // Turned 90 degrees about z: looking along -x.
    g.rotate = [-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0];
    let f1 = Frame::from_game(&g).unwrap();
    let c1 = cascades_of(&f1, b);
    for (a, z) in c0.iter().zip(&c1) {
        assert_eq!(a.texel.to_bits(), z.texel.to_bits());
        assert_eq!(a.size, z.size);
    }
}

#[test]
fn the_sun_is_kept_and_its_turn_measured() {
    let mut k = SunKeep::default();
    assert_eq!(k.turn([0.0, 0.0, 1.0]), None);
    assert_eq!(k.direction([0.0, 0.0, 2.0]), [0.0, 0.0, 1.0]);
    k.take([0.0, 0.0, 1.0]);
    let a = (0.2f32).to_radians();
    let t = k.turn([a.sin(), 0.0, a.cos()]).unwrap();
    assert!((t - f64::from(a)).abs() < 1e-6);
    assert_eq!(k.direction([a.sin(), 0.0, a.cos()]), [0.0, 0.0, 1.0]);
}

/// The turn rule: at the limit a shadow edge's end moves by half the map's texel (no visible
/// step); the near map's limit is the smallest; a low sun shrinks it.
#[test]
fn a_sun_turn_at_the_limit_moves_an_edge_half_a_texel() {
    for (texel, sine) in [(0.83, 0.79), (3.78, 0.79), (12.8, 0.5), (0.83, 0.17)] {
        let limit = turn_limit(texel, sine);
        let edge = SHADOW_REACH * limit / (sine * sine);
        assert!((edge - 0.5 * texel).abs() < 1e-9, "{texel} {sine}: {edge}");
    }
    assert!(turn_limit(0.83, 0.79) < turn_limit(12.8, 0.79));
    assert!(turn_limit(0.83, 0.3) < turn_limit(0.83, 0.79));
    // Below the lowest sun counted the limit stops shrinking.
    assert_eq!(turn_limit(0.83, 0.01), turn_limit(0.83, TURN_MIN_SUN_SINE));
    // At the street's 16:00 sun the near map follows a turn of about a hundredth of a degree.
    assert!(turn_limit(0.83, 0.79).to_degrees() < 0.01);
}

/// One map a frame takes the sun (the furthest past its limit); none under its limit; every
/// map never drawn or far overdue at once.
#[test]
fn the_maps_take_the_sun_one_a_frame_unless_overdue() {
    assert_eq!(sun_turns([0.5, 0.9, 0.2, 0.0]), [false; 4]);
    assert_eq!(sun_turns([1.5, 2.5, 1.2, 0.0]), [false, true, false, false]);
    assert_eq!(sun_turns([1.0, 0.0, 0.0, 0.0]), [true, false, false, false]);
    assert_eq!(
        sun_turns([f64::INFINITY; 4]),
        [true, true, true, true],
        "the first frame draws every map"
    );
    assert_eq!(
        sun_turns([OVERDUE, 3.9, OVERDUE * 2.0, 1.0]),
        [true, false, true, false]
    );
    // Under a steady turn every map is drawn in its turn: none waits more than CASCADES frames.
    let limits = [1.0, 2.0, 4.0, 8.0];
    let mut kept = [0.0f64; 4];
    let mut waited = [0u32; 4];
    for frame in 1..400 {
        let sun = f64::from(frame) * 0.3;
        let over: [f64; 4] = std::array::from_fn(|k| (sun - kept[k]) / limits[k]);
        let take = sun_turns(over);
        for k in 0..4 {
            if take[k] {
                kept[k] = sun;
                waited[k] = 0;
            } else if over[k] >= 1.0 {
                waited[k] += 1;
                assert!(
                    waited[k] <= CASCADES as u32,
                    "map {k} waited at frame {frame}"
                );
            }
        }
    }
}

/// A caster's matrix through the camera's projection gives what the sun sees of it.
#[test]
fn a_caster_drawn_by_the_camera_is_redrawn_from_the_sun() {
    let v = view();
    let f = Frame::from_game(&game()).unwrap();
    let b = basis(wide(f.to_sun));
    let c = cascades_of(&f, b)[0];
    // An off-centre frustum (as a view cut for one eye would be), so each term counts.
    let off_centre = [-0.6f32, 0.9, -0.4, 0.5];
    let [l, r, bt, t] = off_centre.map(f64::from);
    let (n, far) = (f64::from(v.near), f64::from(v.far));
    // The camera's projection (Direct3D: depth 0 to 1, y up).
    let proj: M4 = [
        [2.0 / (r - l), 0.0, -(r + l) / (r - l), 0.0],
        [0.0, 2.0 / (t - bt), -(t + bt) / (t - bt), 0.0],
        [0.0, 0.0, far / (far - n), -n * far / (far - n)],
        [0.0, 0.0, 1.0, 0.0],
    ];
    // An object turned, scaled and placed in view space.
    let (sa, ca) = (0.6f64.sin(), 0.6f64.cos());
    let object_to_view: M4 = [
        [2.0 * ca, -2.0 * sa, 0.0, 40.0],
        [2.0 * sa, 2.0 * ca, 0.0, -30.0],
        [0.0, 0.0, 2.0, 300.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let mvp = mul(&proj, &object_to_view).map(|row| row.map(|v| v as f32));
    let world = world_of(&mvp, off_centre, f.axes(), wide(f.position));
    let m = c.world_to_light(&world);
    for p in [[0.0, 0.0, 0.0], [1.0, 2.0, 3.0], [-5.0, 0.5, 10.0]] {
        let want = apply(&c.view_to_light, {
            let q = apply(&object_to_view, p);
            [q[0], q[1], q[2]]
        });
        let got: [f64; 4] = std::array::from_fn(|i| {
            f64::from(m[i][0]) * p[0]
                + f64::from(m[i][1]) * p[1]
                + f64::from(m[i][2]) * p[2]
                + f64::from(m[i][3])
        });
        for i in 0..4 {
            assert!(
                (want[i] - got[i]).abs() < 1e-5,
                "{p:?} {i}: {want:?} {got:?}"
            );
        }
        assert!((got[3] - 1.0).abs() < 1e-6);
    }
}

/// A map kept from an earlier frame is looked up through this frame's camera: a world point
/// lands where the map drew it, whichever camera looks.
#[test]
fn a_kept_map_is_looked_up_through_this_frames_camera() {
    let mut g = game();
    let f0 = Frame::from_game(&g).unwrap();
    let b = basis(wide(f0.to_sun));
    let c0 = cascades_of(&f0, b)[1];
    g.position[1] += 0.7;
    g.rotate = [-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0];
    let f1 = Frame::from_game(&g).unwrap();
    let p_world = [-69_300.0, 2_200.0, 7_995.0];
    let to_view = |f: &Frame, p: [f64; 3]| {
        let a = f.axes();
        let d: [f64; 3] = std::array::from_fn(|k| p[k] - f64::from(f.position[k]));
        [dot3(a[0], d), dot3(a[1], d), dot3(a[2], d)]
    };
    let drawn = apply(&c0.view_to_light, to_view(&f0, p_world));
    let looked = apply(
        &c0.view_to_light_for(f1.axes(), wide(f1.position)),
        to_view(&f1, p_world),
    );
    // And an object placed there by `world_to_light`.
    let w: World = [
        [1.0, 0.0, 0.0, p_world[0]],
        [0.0, 1.0, 0.0, p_world[1]],
        [0.0, 0.0, 1.0, p_world[2]],
    ];
    let m = c0.world_to_light(&w);
    for k in 0..3 {
        assert!((drawn[k] - looked[k]).abs() < 1e-6, "{drawn:?} {looked:?}");
        assert!(
            (drawn[k] - f64::from(m[k][3])).abs() < 1e-5,
            "{drawn:?} {m:?}"
        );
    }
}

/// A caster touches a map when its sphere overlaps the map's square across the sun's rays,
/// however far along them.
#[test]
fn a_caster_touches_the_maps_it_can_cast_into() {
    let f = Frame::from_game(&game()).unwrap();
    let b = basis(wide(f.to_sun));
    let c = cascades_of(&f, b)[0];
    let centre = c.centre();
    assert!(c.touches(centre, 1.0));
    // Along the sun's ray, far toward the sun: still touches.
    let up: [f64; 3] = std::array::from_fn(|k| centre[k] - 5000.0 * b[2][k]);
    assert!(c.touches(up, 1.0));
    // Across: just outside the square, then reaching into it by its radius.
    let side: [f64; 3] = std::array::from_fn(|k| centre[k] + (c.half + 10.0) * b[0][k]);
    assert!(!c.touches(side, 5.0));
    assert!(c.touches(side, 15.0));
}

#[test]
fn a_sphere_wholly_in_view_is_inside_all_four_sides_and_the_depths() {
    let f = frustum();
    assert!(wholly_in_view(f, [0.0, 0.0, 500.0], 50.0, 10.0, 8000.0));
    // At the edge: the right side at x = 0.767 z.
    let edge = f64::from(f[1]) * 500.0;
    assert!(!wholly_in_view(
        f,
        [edge - 10.0, 0.0, 500.0],
        50.0,
        10.0,
        8000.0
    ));
    assert!(!wholly_in_view(
        f,
        [-edge + 10.0, 0.0, 500.0],
        50.0,
        10.0,
        8000.0
    ));
    let top = f64::from(f[3]) * 500.0;
    assert!(!wholly_in_view(
        f,
        [0.0, top - 10.0, 500.0],
        50.0,
        10.0,
        8000.0
    ));
    assert!(!wholly_in_view(
        f,
        [0.0, -top + 10.0, 500.0],
        50.0,
        10.0,
        8000.0
    ));
    // Behind, too near, too far.
    assert!(!wholly_in_view(f, [0.0, 0.0, -500.0], 50.0, 10.0, 8000.0));
    assert!(!wholly_in_view(f, [0.0, 0.0, 40.0], 50.0, 10.0, 8000.0));
    assert!(!wholly_in_view(f, [0.0, 0.0, 7990.0], 50.0, 10.0, 8000.0));
}

#[test]
fn the_bounds_hold_the_points() {
    let pts = [[1.0f32, 2.0, 3.0], [-1.0, 0.0, 5.0], [3.0, 2.0, 3.0]];
    let (c, r) = bounds(pts.into_iter()).unwrap();
    assert_eq!(c, [1.0, 1.0, 4.0]);
    for p in pts {
        let d = [
            f64::from(p[0]) - c[0],
            f64::from(p[1]) - c[1],
            f64::from(p[2]) - c[2],
        ];
        assert!(dot3(d, d).sqrt() <= r + 1e-9);
    }
    assert!((r - (4.0f64 + 1.0 + 1.0).sqrt()).abs() < 1e-9);
    assert_eq!(bounds(std::iter::empty()), None);
    assert_eq!(bounds([[f32::NAN, 0.0, 0.0]].into_iter()), None);
}

/// A tube of `sides` faces, `radius` and `length` along x, as triangles.
fn tube(radius: f32, length: f32, sides: usize) -> Vec<[[f32; 3]; 3]> {
    let ring = |i: usize, x: f32| {
        let a = i as f32 * std::f32::consts::TAU / sides as f32;
        [x, radius * a.cos(), radius * a.sin()]
    };
    (0..sides)
        .flat_map(|i| {
            let (a0, a1) = (ring(i, 0.0), ring(i + 1, 0.0));
            let (b0, b1) = (ring(i, length), ring(i + 1, length));
            [[a0, b0, a1], [a1, b0, b1]]
        })
        .collect()
}

/// `t` moved by `d`.
fn moved(t: Vec<[[f32; 3]; 3]>, d: [f32; 3]) -> Vec<[[f32; 3]; 3]> {
    t.into_iter()
        .map(|tri| tri.map(|p| [p[0] + d[0], p[1] + d[1], p[2] + d[2]]))
        .collect()
}

#[test]
fn cables_are_thin_and_a_pole_a_sign_and_a_bolt_are_not() {
    // A cable: 1.5 units round, 800 long: one strand as wide as the cable, along it.
    let s = thin_shape(&tube(1.5, 800.0, 8)).expect("a cable").strands;
    assert_eq!(s.len(), 1);
    assert!((s[0].width - 3.0).abs() < 0.01, "{}", s[0].width);
    assert!((s[0].length - 800.0).abs() < 1.0);
    let (a, b) = (s[0].line[0], s[0].line[s[0].line.len() - 1]);
    assert!(a[0].min(b[0]).abs() < 0.01 && (a[0].max(b[0]) - 800.0).abs() < 0.01);
    assert!(s[0]
        .line
        .iter()
        .all(|p| p[1].abs() < 0.01 && p[2].abs() < 0.01));
    // What the old rule (area over length under 12) missed: a cable 6 wide, and three cables
    // side by side in one geometry (Goodsprings' telegraph line).
    assert!(thin_shape(&tube(3.0, 1200.0, 6)).is_some());
    let mut three = tube(2.0, 1200.0, 6);
    three.extend(moved(tube(2.0, 1200.0, 6), [0.0, 40.0, 0.0]));
    three.extend(moved(tube(2.0, 1200.0, 6), [0.0, 80.0, 0.0]));
    assert_eq!(thin_shape(&three).expect("three cables").strands.len(), 3);
    // A degenerate triangle (a strip joining its runs) joins nothing.
    let mut joined = tube(2.0, 1200.0, 6);
    let (p, q) = (joined[0][0], [0.0, 40.0 + 2.0, 0.0]);
    joined.push([p, p, q]);
    joined.extend(moved(tube(2.0, 1200.0, 6), [0.0, 40.0, 0.0]));
    assert_eq!(strands(&joined).len(), 2);
    // A telegraph pole: 15 round, 700 long.
    assert!(thin_shape(&tube(15.0, 700.0, 8)).is_none());
    // A pole with its wire in one geometry: drawn as a whole, as before.
    let mut pole = tube(15.0, 700.0, 8);
    pole.extend(moved(tube(1.5, 800.0, 8), [0.0, 0.0, 300.0]));
    assert_eq!(strands(&pole).len(), 2);
    assert!(thin_shape(&pole).is_none());
    // ... but its wire is taken out of it (as Goodsprings' telegraph line, poles and wires one
    // geometry): cast as a cable, the pole's triangles (the first 16) drawn on their own.
    let body = Body::of(&pole, true).unwrap();
    let t = body.thin.expect("its wire");
    assert!(!t.ribbons && t.strands.len() == 1 && t.strands[0].width < 4.0);
    assert_eq!(*body.solid.unwrap(), (0..16).collect::<Vec<u32>>());
    // A sign or a fence: a flat strip 100 wide, 800 long (two triangles).
    let quad = [
        [[0.0, 0.0, 0.0], [800.0, 0.0, 0.0], [0.0, 100.0, 0.0]],
        [[800.0, 0.0, 0.0], [800.0, 100.0, 0.0], [0.0, 100.0, 0.0]],
    ];
    assert!(thin_shape(&quad).is_none());
    // A bolt: thin but short.
    assert!(thin_shape(&tube(1.0, 10.0, 8)).is_none());
    assert!(thin_shape(&[]).is_none());
    assert!(Body::of(&[], true).is_none());
    assert!(Body::of(&tube(1.5, 800.0, 8), true).unwrap().thin.is_some());
    // Not split (a geometry the game keeps writing): drawn whole.
    assert!(Body::of(&tube(1.5, 800.0, 8), false)
        .unwrap()
        .thin
        .is_none());
    assert!(Body::of(&tube(15.0, 700.0, 8), true)
        .unwrap()
        .thin
        .is_none());
}

#[test]
fn a_sagging_cables_line_follows_its_sag() {
    // A cable 1200 long hanging 60 units in its middle (a parabola), in 24 rings.
    let ring = |i: usize, s: usize| {
        let x = i as f32 * 50.0;
        let sag = 60.0 * (1.0 - ((x - 600.0) / 600.0).powi(2));
        let a = s as f32 * std::f32::consts::TAU / 6.0;
        [x, 2.0 * a.cos(), 2.0 * a.sin() - sag]
    };
    let mut t = Vec::new();
    for i in 0..24 {
        for s in 0..6 {
            let (a0, a1, b0, b1) = (
                ring(i, s),
                ring(i, s + 1),
                ring(i + 1, s),
                ring(i + 1, s + 1),
            );
            t.push([a0, b0, a1]);
            t.push([a1, b0, b1]);
        }
    }
    let s = thin_shape(&t).expect("a cable").strands;
    let middle = s[0]
        .line
        .iter()
        .min_by(|a, b| (a[0] - 600.0).abs().total_cmp(&(b[0] - 600.0).abs()))
        .unwrap();
    assert!((middle[2] + 60.0).abs() < 3.0, "{middle:?}");
    assert!((s[0].width - 4.0).abs() < 0.3, "{}", s[0].width);
}

#[test]
fn a_cable_is_drawn_two_texels_wide_with_its_real_share() {
    let f = Frame::from_game(&game()).unwrap();
    let c = cascades_of(&f, basis([0.0, 0.0, 1.0]))[0];
    let texel = c.half * 2.0 / f64::from(THIN_SIZE);
    // (A round cable three texels wide is still a cable here.)
    assert!(texel * 3.0 < THIN_WIDTH, "{texel}");
    let w: World = [
        [1.0, 0.0, 0.0, f64::from(f.position[0])],
        [0.0, 1.0, 0.0, f64::from(f.position[1])],
        [0.0, 0.0, 1.0, f64::from(f.position[2])],
    ];
    // A round cable (long for its width), or a ribbon 20 wide.
    let strand = |width: f64| Strand {
        line: vec![[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [200.0, 0.0, 0.0]],
        width,
        length: if width < THIN_WIDTH { 1e5 } else { 200.0 },
        area: 0.0,
        piece: 0,
    };
    let mut q = Vec::new();
    thin_quads(&c, &w, &[strand(texel / 4.0)], true, &mut q);
    // Two segments, six corners each; drawn two texels wide (in clip units, the square 2
    // across), covering an eighth: the cable's own width.
    assert_eq!(q.len(), 12);
    let across = ((q[1][0] - q[0][0]).powi(2) + (q[1][1] - q[0][1]).powi(2)).sqrt();
    assert!((f64::from(across) - THIN_DRAWN * texel / c.half).abs() < 1e-5);
    assert!(q
        .iter()
        .all(|v| (v[3] - 0.125).abs() < 1e-6 && (f64::from(v[4]) - 2.0 * texel).abs() < 1e-3));
    // Wider than that: drawn as wide as it is, whole.
    q.clear();
    thin_quads(&c, &w, &[strand(texel * 3.0)], true, &mut q);
    assert!(q.iter().all(|v| v[3] == 1.0));
    // Its depth is the map's, less the middle.
    let mid = c.world_to_light(&w)[2][3] - 0.5;
    assert!((q[0][2] - mid).abs() < 1e-6);
    // A ribbon (its cable in its texture's alpha, added by its own pipeline): its quads carry
    // no coverage, only its depth over its width and the band its alpha is spread over.
    q.clear();
    thin_quads(&c, &w, &[strand(20.0)], true, &mut q);
    assert_eq!(q.len(), 12);
    assert!(q
        .iter()
        .all(|v| v[3] == 0.0 && (f64::from(v[4]) - THIN_DRAWN * texel).abs() < 1e-3));
    // One geometry of a ribbon and a round cable: each drawn as what it is (the round one
    // keeps its coverage beside a ribbon).
    q.clear();
    thin_quads(&c, &w, &[strand(20.0), strand(texel / 4.0)], true, &mut q);
    assert_eq!(q.len(), 24);
    assert!(q[..12].iter().all(|v| v[3] == 0.0));
    assert!(q[12..].iter().all(|v| (v[3] - 0.125).abs() < 1e-6));
    // Where no ribbon's alpha is drawn (past the cut-out cascades): the round one alone.
    q.clear();
    thin_quads(&c, &w, &[strand(20.0), strand(texel / 4.0)], false, &mut q);
    assert_eq!(q.len(), 12);
    assert!(q.iter().all(|v| (v[3] - 0.125).abs() < 1e-6));
}

#[test]
fn a_ribbon_with_a_round_wire_draws_only_its_ribbon_from_its_alpha() {
    // A ribbon 20 wide (28 triangles) and a round wire (96) in one geometry.
    let mut line = strip(20.0, 700.0, 14);
    line.extend(moved(tube(1.5, 800.0, 8), [0.0, 60.0, 300.0]));
    let body = Body::of(&line, true).unwrap();
    let t = body.thin.as_ref().expect("cables");
    assert!(t.ribbons && t.rounds && t.strands.len() == 2);
    assert_eq!(
        *body.ribbon_tris.expect("its ribbons' own list"),
        (0..28).collect::<Vec<u32>>()
    );
    assert!(body.solid.is_none());
    // For when its strip is no cable (opaque, or too opaque a texture): the round wire alone,
    // and everything else (the strip's 28 triangles) for the depth maps.
    let r = body.rounds.as_ref().expect("its round wire alone");
    assert!(!r.ribbons && r.rounds && r.strands.len() == 1 && r.strands[0].thin());
    assert_eq!(
        *body.strips.expect("the rest's own list"),
        (0..28).collect::<Vec<u32>>()
    );
    // Ribbons alone: their alpha drawn from the game's own draw (no list), nothing round.
    let alone = Body::of(&strip(20.0, 700.0, 14), true).unwrap();
    assert!(alone.rounds.is_none() && alone.strips.is_none());
    assert!(alone.thin.unwrap().ribbons && alone.ribbon_tris.is_none());
}

#[test]
fn a_ribbon_texture_is_mostly_clear() {
    use wgpu::TextureFormat as T;
    // Eight texels, one opaque (a cable on its strip): a cable's.
    let cable: Vec<u8> = (0..8)
        .flat_map(|i| [0u8, 0, 0, if i == 3 { 255 } else { 0 }])
        .collect();
    let m = mean_alpha(T::Bgra8Unorm, 8, 1, &cable).unwrap();
    assert!((m - 0.125).abs() < 1e-6 && ribbon_texture(m));
    // Half opaque (a fence, a grille): not a cable's.
    let fence: Vec<u8> = (0..8)
        .flat_map(|i| [0u8, 0, 0, if i % 2 == 0 { 255 } else { 0 }])
        .collect();
    assert!(!ribbon_texture(
        mean_alpha(T::Bgra8Unorm, 8, 1, &fence).unwrap()
    ));
    // Not known: not a cable's.
    assert!(!ribbon_texture(f32::NAN));
    assert_eq!(mean_alpha(T::R8Unorm, 1, 1, &[0]), None);
    assert_eq!(mean_alpha(T::Bgra8Unorm, 128, 128, &[0; 65536]), None);
    // Block formats: one bit (a block whose colours are in order has index 3 clear), four
    // bits, and two ends with indices between.
    let bc1 = [0u8, 0, 1, 0, 0xFF, 0xFF, 0xFF, 0xFF];
    assert_eq!(mean_alpha(T::Bc1RgbaUnorm, 4, 4, &bc1), Some(0.0));
    let bc1_opaque = [1u8, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF];
    assert_eq!(mean_alpha(T::Bc1RgbaUnorm, 4, 4, &bc1_opaque), Some(1.0));
    let mut bc2 = [0u8; 16];
    bc2[0] = 0x0F;
    assert!((mean_alpha(T::Bc2RgbaUnorm, 4, 4, &bc2).unwrap() - 1.0 / 16.0).abs() < 1e-6);
    let mut bc3 = [0u8; 16];
    bc3[0] = 255;
    assert_eq!(mean_alpha(T::Bc3RgbaUnorm, 4, 4, &bc3), Some(1.0));
    // A level under a block's size reads only its own texels: a 1 x 1 level of index 1 (b[1]).
    let mut bc3 = [0u8; 16];
    bc3[1] = 51;
    bc3[2] = 1;
    assert!((mean_alpha(T::Bc3RgbaUnorm, 1, 1, &bc3).unwrap() - 0.2).abs() < 1e-6);
}

/// A flat strip, `width` across (y) and `length` along x, in `n` quads.
fn strip(width: f32, length: f32, n: usize) -> Vec<[[f32; 3]; 3]> {
    (0..n)
        .flat_map(|i| {
            let (x0, x1) = (
                length * i as f32 / n as f32,
                length * (i + 1) as f32 / n as f32,
            );
            let (a, b, c, d) = (
                [x0, 0.0, 0.0],
                [x1, 0.0, 0.0],
                [x1, width, 0.0],
                [x0, width, 0.0],
            );
            [[a, b, c], [a, c, d]]
        })
        .collect()
}

#[test]
fn a_ribbon_is_a_cable_and_a_round_pole_is_not() {
    // Cut-out ribbons (20 wide here; the game's are 8 to 54), 700 long, several in a geometry,
    // with a small bit (a clamp) beside them.
    let mut line = strip(20.0, 700.0, 14);
    line.extend(moved(strip(20.0, 700.0, 14), [0.0, 60.0, 0.0]));
    line.extend(moved(tube(3.0, 12.0, 6), [0.0, 30.0, 0.0]));
    let t = thin_shape(&line).expect("ribbons");
    assert!(t.ribbons);
    assert_eq!(t.strands.len(), 2);
    assert!(
        (t.strands[0].width - 20.0).abs() < 0.5,
        "{}",
        t.strands[0].width
    );
    // A round pole as thick is no ribbon (its area about pi times its length by its width).
    assert!(thin_shape(&tube(10.0, 700.0, 8)).is_none());
    // A wide sign is none either; nor a geometry of ribbons with a large other piece.
    assert!(thin_shape(&strip(100.0, 700.0, 4)).is_none());
    // Wider than the cable strips measured (8 to 54): no ribbon, however long (review of #693).
    assert!(thin_shape(&strip(100.0, 1000.0, 40)).is_none());
    assert!(thin_shape(&strip(60.0, 1000.0, 40)).is_some());
    let mut with_pole = strip(20.0, 700.0, 14);
    with_pole.extend(moved(tube(15.0, 700.0, 8), [0.0, 200.0, 0.0]));
    assert!(thin_shape(&with_pole).is_none());
    // Round cables alone are no ribbons.
    assert!(!thin_shape(&tube(1.5, 800.0, 8)).unwrap().ribbons);
}

#[test]
fn a_geometry_written_again_is_the_same_geometry() {
    let mut streams = [(0u64, 0u64, 0u64); 8];
    streams[0] = (0x1000, 64, 7);
    let a = GeoKey {
        pipe: 3,
        streams,
        index: (0x2000, 9),
        start: 12,
        count: 300,
        base_vertex: 0,
    };
    let mut b = a.clone();
    b.streams[0].2 = 8;
    b.index.1 = 10;
    assert_ne!(a, b);
    assert_eq!(a.geometry(), b.geometry());
    let mut other = b.clone();
    other.streams[0].1 = 128;
    assert_ne!(a.geometry(), other.geometry());
    assert_eq!(a.geometry().streams[0], (0x1000, 64, 0));
}

#[test]
fn the_sky_and_the_far_land_cast_nothing_and_a_pole_does() {
    let camera = [1000.0, 2000.0, 300.0];
    let at = |p: [f64; 3], scale: f64| -> World {
        [
            [scale, 0.0, 0.0, p[0]],
            [0.0, scale, 0.0, p[1]],
            [0.0, 0.0, scale, p[2]],
        ]
    };
    // A pole (radius 360) next to the camera, and one 9000 units off: both cast.
    assert!(casts(
        &at([1100.0, 2100.0, 300.0], 1.0),
        ([0.0; 3], 360.0),
        camera
    ));
    assert!(casts(
        &at([10000.0, 2000.0, 0.0], 1.0),
        ([0.0; 3], 360.0),
        camera
    ));
    // The sky's clouds: a sphere round the camera wider than MAX_AROUND_CAMERA (here its
    // radius comes from the object's scale); just under it, around the camera, it still casts.
    assert!(!casts(&at(camera, 100.0), ([0.0; 3], 25.0), camera));
    assert!(casts(
        &at(camera, 1.0),
        ([0.0; 3], MAX_AROUND_CAMERA - 1.0),
        camera
    ));
    // A far land block larger than the maps reach, away from the camera: none; at the limit: casts.
    let far = [60000.0, 2000.0, 0.0];
    assert!(!casts(
        &at(far, 1.0),
        ([0.0; 3], MAX_CASTER_RADIUS + 1.0),
        camera
    ));
    assert!(casts(&at(far, 1.0), ([0.0; 3], MAX_CASTER_RADIUS), camera));
    // A tower the camera stands inside the bounding sphere of (Lucky 38 from the plaza, run
    // pf-s12a: radius 4350, its middle 2579 units off, its origin at its foot): it casts.
    let foot = [camera[0] + 2579.0, camera[1], camera[2] - 900.0];
    let tower = at(foot, 1.0);
    assert!(casts(&tower, ([0.0, 0.0, 900.0], 4350.0), camera));
    // The same placed at the camera (the sky's root): a piece of the sky, none; just past
    // SKY_ORIGIN from it: a building.
    assert!(!casts(
        &at(camera, 1.0),
        ([0.0, 0.0, 900.0], 4350.0),
        camera
    ));
    let edge = |d: f64| at([camera[0] + d, camera[1], camera[2]], 1.0);
    assert!(!casts(&edge(SKY_ORIGIN), ([0.0; 3], 4350.0), camera));
    assert!(casts(&edge(SKY_ORIGIN + 0.5), ([0.0; 3], 4350.0), camera));
}

#[test]
fn half_floats_read_as_ieee_says() {
    assert_eq!(half_to_f32(0x3c00), 1.0);
    assert_eq!(half_to_f32(0xc000), -2.0);
    assert_eq!(half_to_f32(0x3555), 0.333_251_95);
    assert_eq!(half_to_f32(0x0001), 2f32.powi(-24));
    assert_eq!(half_to_f32(0x7c00), f32::INFINITY);
    assert!(half_to_f32(0x7e00).is_nan());
    assert_eq!(half_to_f32(0x7bff), 65504.0);
}

fn at(x: f64, y: f64, z: f64) -> World {
    [[1.0, 0.0, 0.0, x], [0.0, 1.0, 0.0, y], [0.0, 0.0, 1.0, z]]
}

/// The cache keeps a caster drawn again in its place, adds one in a new place (a second copy
/// of the same geometry, or the same one moved) and lets go of what the sweep says is gone;
/// each change gives the world sphere that decides which maps are drawn again.
#[test]
fn the_cache_keeps_adds_and_lets_go() {
    let mut c: Cache<u32, &str> = Cache::default();
    let local = ([0.0, 0.0, 1.0], 2.0);
    assert_eq!(
        c.see(7, at(10.0, 0.0, 0.0), local, 1, false, || "a"),
        Some(([10.0, 0.0, 1.0], 2.0))
    );
    // The same place a frame later, the camera's rounding aside: kept.
    assert_eq!(
        c.see(7, at(10.004, 0.0, 0.0), local, 2, false, || "b"),
        None
    );
    assert_eq!(c.len(), 1);
    assert_eq!(c.iter().next().unwrap().seen, 2);
    // The same geometry elsewhere: a second place.
    assert!(c
        .see(7, at(50.0, 0.0, 0.0), local, 2, false, || "c")
        .is_some());
    assert_eq!(c.len(), 2);
    // Scaled: the sphere grows with it.
    let big = [
        [3.0, 0.0, 0.0, 0.0],
        [0.0, 3.0, 0.0, 0.0],
        [0.0, 0.0, 3.0, 0.0],
    ];
    assert_eq!(
        c.see(8, big, local, 2, false, || "d"),
        Some(([0.0, 0.0, 3.0], 6.0))
    );
    // Moved: a new place; the sweep lets the old one go when told it is gone.
    assert!(c
        .see(7, at(10.0, 5.0, 0.0), local, 3, false, || "e")
        .is_some());
    let gone = c.sweep(|_, i| i.seen != 3 && i.payload != "d");
    assert_eq!(gone.len(), 2);
    assert!(gone.iter().all(|(k, _, m)| *k == 7 && !m));
    let spheres: Vec<_> = gone.iter().map(|(_, s, _)| *s).collect();
    assert!(
        spheres.contains(&([10.0, 0.0, 1.0], 2.0)) && spheres.contains(&([50.0, 0.0, 1.0], 2.0))
    );
    assert_eq!(c.iter_keyed().filter(|(k, _)| **k == 7).count(), 1);
    assert_eq!(c.len(), 2);
    let mut left: Vec<&str> = c.iter().map(|i| i.payload).collect();
    left.sort();
    assert_eq!(left, ["d", "e"]);
    assert!(c.sweep(|_, _| false).is_empty());
    assert!(!c.is_empty());
    assert_eq!(c.sweep(|_, _| true).len(), 2);
    assert!(c.is_empty());
}

/// The camera at `position` looking along +z (right +x, up +y), a 90-degree view, depths 10 to
/// 10000: the pairing rule the device uses.
fn mover_at(
    position: [f64; 3],
) -> impl Fn(&Instance<&'static str>, &Instance<&'static str>) -> bool {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    mover([-1.0, 1.0, -1.0, 1.0], position, axes, 10.0, 10000.0)
}

fn moving_of(c: &Cache<u32, &'static str>) -> Vec<&'static str> {
    let mut m: Vec<&str> = c.iter().filter(|i| i.moving).map(|i| i.payload).collect();
    m.sort();
    m
}

/// Motion is decided per place. Two copies of one geometry (fence posts sharing a buffer): as
/// the camera moves, one leaves the view and a third comes in near where it was: nothing moves,
/// and the copy out of sight is kept (it still casts into view). A copy hidden in view while
/// another comes far from it: no move either.
#[test]
fn a_copy_leaving_the_view_as_another_comes_is_no_move() {
    let local = ([0.0, 0.0, 0.0], 2.0);
    let mut c: Cache<u32, &str> = Cache::default();
    c.see(7, at(-900.0, 0.0, 1000.0), local, 1, false, || "left");
    c.see(7, at(0.0, 0.0, 1000.0), local, 1, false, || "stays");
    // Frame 2, the camera 300 to the right: "left" is out of the view (its edge 140 past the
    // view's left side), "stays" is drawn again, "new" comes 250 from "left", inside the view.
    c.see(7, at(0.0, 0.0, 1000.0), local, 2, false, || "x");
    let came = [7u32];
    assert!(c
        .see(7, at(-650.0, 0.0, 1000.0), local, 2, false, || "new")
        .is_some());
    assert_eq!(c.mark_moves(2, &came, 100, mover_at([300.0, 0.0, 0.0])), 0);
    assert!(moving_of(&c).is_empty());
    assert!(c.iter().all(|i| !i.left && !i.moved_on(2)));
    assert!(c.sweep(|_, i| i.moved_on(2)).is_empty());
    assert_eq!(c.len(), 3);
    // Frame 3, the camera still: "stays" and "new" drawn, "left" not (out of sight), and a
    // fourth copy comes far from everything: no move.
    c.see(7, at(0.0, 0.0, 1000.0), local, 3, false, || "x");
    c.see(7, at(-650.0, 0.0, 1000.0), local, 3, false, || "x");
    assert!(c
        .see(7, at(600.0, 0.0, 3000.0), local, 3, false, || "far")
        .is_some());
    assert_eq!(c.mark_moves(3, &came, 100, mover_at([300.0, 0.0, 0.0])), 0);
    // Frame 4, the camera still: "far" hidden in view (not drawn) and another comes 1000
    // from it: no move (too far to be the same object moved).
    c.see(7, at(0.0, 0.0, 1000.0), local, 4, false, || "x");
    c.see(7, at(-650.0, 0.0, 1000.0), local, 4, false, || "x");
    assert!(c
        .see(7, at(600.0, 0.0, 2000.0), local, 4, false, || "far2")
        .is_some());
    assert_eq!(c.mark_moves(4, &came, 100, mover_at([300.0, 0.0, 0.0])), 0);
    assert!(moving_of(&c).is_empty());
    assert!(c.sweep(|_, i| i.moved_on(4)).is_empty());
}

/// A real move is found whatever other copies of the geometry do in the same frame: a can
/// moves as a second copy leaves the view (two old places, one new), then as a third copy
/// comes in (one old, two new); the copy out of sight is kept. When the camera turns so that
/// the moving place's old place is out of the view, a new place inside the old place's own
/// sphere is still that object moved.
#[test]
fn a_real_move_is_found_whatever_other_copies_do() {
    let local = ([0.0, 0.0, 0.0], 2.0);
    let mut c: Cache<u32, &'static str> = Cache::default();
    let came = [9u32];
    let here = mover_at([0.0; 3]);
    c.see(9, at(0.0, 0.0, 1000.0), local, 1, false, || "can");
    c.see(9, at(100.0, 0.0, 1000.0), local, 1, false, || "can2");
    // Out of the view (x 1.2 times the depth), drawn while the camera still saw it.
    c.see(9, at(-1200.0, 0.0, 1000.0), local, 1, false, || "out");
    // Frame 2: the can moves 5, "can2" stays, "out" is not drawn.
    c.see(9, at(100.0, 0.0, 1000.0), local, 2, false, || "x");
    c.see(9, at(5.0, 0.0, 1000.0), local, 2, false, || "can'");
    assert_eq!(c.mark_moves(2, &came, 100, &here), 1);
    assert_eq!(moving_of(&c), ["can'"]);
    let gone = c.sweep(|_, i| i.moved_on(2));
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].1 .0, [0.0, 0.0, 1000.0]);
    assert!(c.iter().any(|i| i.payload == "out" && !i.left));
    // Frame 3: the can moves 5 more as a third copy comes in far from it.
    c.see(9, at(100.0, 0.0, 1000.0), local, 3, false, || "x");
    c.see(9, at(10.0, 0.0, 1000.0), local, 3, false, || "can''");
    c.see(9, at(500.0, 0.0, 1000.0), local, 3, false, || "more");
    assert_eq!(c.mark_moves(3, &came, 100, &here), 1);
    assert_eq!(moving_of(&c), ["can'", "can''"]);
    assert_eq!(c.sweep(|_, i| i.moved_on(3)).len(), 1);
    // Frame 4: the camera turned (now at x 1100: the old place is out of the view); the can
    // moved 1 (inside its own sphere): still a move. Frame 5: 3 more (outside it, the old
    // place out of the view): not a move.
    c.see(9, at(11.0, 0.0, 1000.0), local, 4, false, || "can'''");
    assert_eq!(c.mark_moves(4, &came, 100, mover_at([1100.0, 0.0, 0.0])), 1);
    assert!(c.iter().any(|i| i.payload == "can''" && i.left));
    c.sweep(|_, i| i.moved_on(4));
    c.see(9, at(14.0, 0.0, 1000.0), local, 5, false, || "far");
    assert_eq!(c.mark_moves(5, &came, 100, mover_at([1100.0, 0.0, 0.0])), 0);
}

/// A moving place that has stood still for [`SETTLE`] frames is still again (the still maps
/// take it, so it casts from out of sight too); one that came later, or is not drawn, is not.
#[test]
fn a_moving_place_standing_still_is_still_again() {
    let local = ([0.0, 0.0, 0.0], 2.0);
    let mut c: Cache<u32, &'static str> = Cache::default();
    c.see(1, at(0.0, 0.0, 1000.0), local, 10, true, || "a");
    c.see(1, at(50.0, 0.0, 1000.0), local, 20, true, || "b");
    c.see(1, at(90.0, 0.0, 1000.0), local, 10, true, || "c");
    let now = 10 + SETTLE;
    c.see(1, at(0.0, 0.0, 1000.0), local, now, true, || "x");
    c.see(1, at(50.0, 0.0, 1000.0), local, now, true, || "x");
    assert!(c.settle(now - 1, SETTLE).is_empty());
    assert_eq!(c.settle(now, SETTLE), [([0.0, 0.0, 1000.0], 2.0)]);
    assert_eq!(moving_of(&c), ["b", "c"]);
    assert!(c.settle(now, SETTLE).is_empty());
}

/// One object moved a little between frames, in view: its new place moves and its old place
/// is let go; the next frame's place moves on from the moving one; two moved together are
/// paired nearest first; a written geometry moves from the start; the room is kept to.
#[test]
fn a_place_moved_in_view_moves_and_its_old_place_goes() {
    let local = ([0.0, 0.0, 0.0], 2.0);
    let mut c: Cache<u32, &str> = Cache::default();
    let came = [7u32];
    c.see(7, at(0.0, 0.0, 1000.0), local, 1, false, || "a");
    c.see(7, at(10.0, 0.0, 1000.0), local, 2, false, || "b");
    assert_eq!(c.mark_moves(2, &came, 100, mover_at([0.0; 3])), 1);
    assert_eq!(moving_of(&c), ["b"]);
    let gone = c.sweep(|_, i| i.moved_on(2));
    // The old place was still (in the still maps): its going redraws them.
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].1, ([0.0, 0.0, 1000.0], 2.0));
    assert!(!gone[0].2);
    c.see(7, at(20.0, 0.0, 1000.0), local, 3, false, || "c");
    assert_eq!(c.mark_moves(3, &came, 100, mover_at([0.0; 3])), 1);
    assert_eq!(moving_of(&c), ["b", "c"]);
    let gone = c.sweep(|_, i| i.moved_on(3));
    // The moving place was in no still map.
    assert_eq!(gone.len(), 1);
    assert!(gone[0].2);
    // Gone the next frame (not drawn): let go at once.
    assert_eq!(c.sweep(|_, i| i.moved_on(4)).len(), 1);
    assert!(c.is_empty());
    // Two moved together, each from the nearest old place (q2 paired with p, the farther one,
    // would leave p2 260 from q: too far, and p2 would not move).
    c.see(8, at(0.0, 0.0, 1000.0), local, 10, false, || "p");
    c.see(8, at(200.0, 0.0, 1000.0), local, 10, false, || "q");
    c.see(8, at(190.0, 0.0, 1000.0), local, 11, false, || "q2");
    c.see(8, at(-60.0, 0.0, 1000.0), local, 11, false, || "p2");
    assert_eq!(c.mark_moves(11, &[8u32], 100, mover_at([0.0; 3])), 2);
    assert_eq!(moving_of(&c), ["p2", "q2"]);
    let mut gone: Vec<f64> = c
        .sweep(|_, i| i.moved_on(11))
        .iter()
        .map(|g| g.1 .0[0])
        .collect();
    gone.sort_by(f64::total_cmp);
    assert_eq!(gone, [0.0, 200.0]);
    // No room: nothing marked.
    c.see(9, at(0.0, 0.0, 1000.0), local, 20, false, || "r");
    c.see(9, at(5.0, 0.0, 1000.0), local, 21, false, || "r2");
    assert_eq!(c.mark_moves(21, &[9u32], 0, mover_at([0.0; 3])), 0);
    // Written: moving from the start.
    c.see(10, at(0.0, 0.0, 1000.0), local, 21, true, || "w");
    assert!(c.iter().any(|i| i.payload == "w" && i.moving));
}

#[test]
fn a_sphere_reaches_into_the_view_unless_wholly_outside_a_side() {
    let f = [-1.0, 1.0, -1.0, 1.0];
    assert!(partly_in_view(f, [0.0, 0.0, 100.0], 1.0, 10.0, 1000.0));
    // Just past the left side, its edge still in.
    assert!(partly_in_view(f, [-101.0, 0.0, 100.0], 1.0, 10.0, 1000.0));
    assert!(!partly_in_view(f, [-103.0, 0.0, 100.0], 1.0, 10.0, 1000.0));
    assert!(!partly_in_view(f, [103.0, 0.0, 100.0], 1.0, 10.0, 1000.0));
    assert!(!partly_in_view(f, [0.0, -103.0, 100.0], 1.0, 10.0, 1000.0));
    assert!(!partly_in_view(f, [0.0, 103.0, 100.0], 1.0, 10.0, 1000.0));
    // Behind the near plane and past the far one.
    assert!(!partly_in_view(f, [0.0, 0.0, 8.0], 1.0, 10.0, 1000.0));
    assert!(partly_in_view(f, [0.0, 0.0, 9.5], 1.0, 10.0, 1000.0));
    assert!(!partly_in_view(f, [0.0, 0.0, 1002.0], 1.0, 10.0, 1000.0));
}

#[test]
fn the_frame_words_carry_it() {
    let f = Frame::from_game(&game()).unwrap();
    assert_eq!(Frame::from_words(&f.to_words()), Some(f));
    assert_eq!(Frame::from_words(&[0; 16]), None);
    assert_eq!(Frame::from_words(&f.to_words()[..15]), None);
    let len = (0.3f32 * 0.3 + 0.2 * 0.2 + 0.9 * 0.9).sqrt();
    assert!((f.to_sun[2] - 0.9 / len).abs() < 1e-6);
    // No sun: indoors, the sun down or too low, dark.
    for g in [
        scene_light::GameView {
            interior: true,
            ..game()
        },
        scene_light::GameView {
            to_sun: Some([1.0, 0.0, 0.01]),
            ..game()
        },
        scene_light::GameView {
            to_sun: None,
            ..game()
        },
        scene_light::GameView {
            sun_colour: [0.0; 3],
            ..game()
        },
        scene_light::GameView {
            position: [f32::NAN, 0.0, 0.0],
            ..game()
        },
    ] {
        assert_eq!(Frame::from_game(&g), None, "{g:?}");
    }
}

#[test]
fn its_state_is_no_direct3d_transform_nor_the_new_lightings() {
    const { assert!(STATE > 511) };
    assert_ne!(STATE, scene_light::STATE);
    assert_eq!(&STATE.to_le_bytes(), b"NVSS");
}

#[test]
fn the_step_is_valid_wgsl() {
    for (ms, view) in [(false, 0), (true, 0), (false, 1), (true, 1)] {
        let src = step_shader_with(ms, view);
        let module = naga::front::wgsl::parse_str(&src)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("ms {ms}: {e:?}"));
    }
}

/// A pixel shader's tokens: `ps_3_0`, a constant table of `names` (float4, register, count),
/// `body`, the end.
fn pixel_shader(names: &[(&str, u16, u16)], body: &[u32]) -> Vec<u32> {
    shader_tokens(0xFFFF_0300, names, body)
}

/// A shader's tokens of version token `version`, as [`pixel_shader`].
fn shader_tokens(version: u32, names: &[(&str, u16, u16)], body: &[u32]) -> Vec<u32> {
    let mut b = Vec::new();
    for v in [28u32, 0, version, names.len() as u32, 28, 0, 0] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    let strings = 28 + 20 * names.len();
    let mut text = Vec::new();
    for &(name, index, count) in names {
        b.extend_from_slice(&((strings + text.len()) as u32).to_le_bytes());
        for v in [
            if name.ends_with("Map") { 3u16 } else { 2 },
            index,
            count,
            0,
        ] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&[0; 8]);
        text.extend_from_slice(name.as_bytes());
        text.push(0);
    }
    b.extend(text);
    b.resize(b.len().div_ceil(4) * 4, 0);
    let mut t = vec![version];
    let words: Vec<u32> = std::iter::once(u32::from_le_bytes(*b"CTAB"))
        .chain(
            b.chunks_exact(4)
                .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])),
        )
        .collect();
    t.push(0xFFFE | ((words.len() as u32) << 16));
    t.extend(words);
    t.extend_from_slice(body);
    t.push(0x0000_FFFF);
    t
}

/// A lit pixel shader's variant multiplies every read of the sun's light colour (and nothing
/// else) by the visibility, takes the lookup in group 3, and is valid WGSL; a shader lit by a
/// point light alone (no ambient) has no variant.
#[test]
fn a_lit_pixel_shaders_variant_shadows_the_sun_colour_alone() {
    use crate::sm::{self, wgsl};
    // mov r0, c3; add r0, r0, c1; mov oC0, r0.
    let body = [
        1 | (2 << 24),
        0x800F_0000,
        0xA0E4_0003,
        2 | (3 << 24),
        0x800F_0000,
        0x80E4_0000,
        0xA0E4_0001,
        1 | (2 << 24),
        0x800F_0800,
        0x80E4_0000,
    ];
    let lit = sm::parse(&pixel_shader(
        &[("AmbientColor", 1, 1), ("PSLightColor", 3, 2)],
        &body,
    ))
    .unwrap();
    assert_eq!(wgsl::sun_register(&lit), Some(3));
    let link = wgsl::Link {
        inputs: Vec::new(),
        varyings: Vec::new(),
        centroid: Vec::new(),
        clip: wgsl::Clip::Off,
        count: false,
        fixed: true,
        storage: false,
    };
    let plain = wgsl::convert(&lit, &link).unwrap();
    let src = wgsl::convert_with_sun(&lit, &link, true, false).unwrap();
    assert!(!plain.contains("sun_lit"));
    assert!(
        src.contains("(C.c[3] * vec4<f32>(vec3<f32>(sun_lit), 1.0))"),
        "{src}"
    );
    assert!(src.contains("C.c[1]") && !src.contains("C.c[1] * vec4<f32>(vec3<f32>(sun_lit)"));
    assert!(src.contains("sun_lit = sun_visibility(input.frag);"));
    assert!(src.contains("@group(3) @binding(0) var<uniform> SL"));
    let module =
        naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{e:?}"));
    // A point light's pass: no ambient, no sun.
    let point = sm::parse(&pixel_shader(
        &[("PSLightColor", 3, 1), ("AttMapXY", 1, 1)],
        &body,
    ))
    .unwrap();
    assert_eq!(wgsl::sun_register(&point), None);
    assert!(wgsl::convert_with_sun(&point, &link, true, false).is_err());
}

/// One shadow a character: with the characters cast, a lit pixel shader's variant reads the
/// game's own projected actor shadows (`ShadowMap`) as lit; with them off it samples them as
/// the game does. Valid WGSL both ways.
#[test]
fn with_the_characters_cast_the_games_actor_shadow_reads_as_lit() {
    use crate::sm::{self, wgsl};
    // dcl_2d s6; texld r1, c0, s6; mul r0, c3, r1; add r0, r0, c1; mov oC0, r0.
    let body = [
        31 | (2 << 24),
        0x9000_0000,
        0xA00F_0806,
        66 | (3 << 24),
        0x800F_0001,
        0xA0E4_0000,
        0xA0E4_0806,
        5 | (3 << 24),
        0x800F_0000,
        0xA0E4_0003,
        0x80E4_0001,
        2 | (3 << 24),
        0x800F_0000,
        0x80E4_0000,
        0xA0E4_0001,
        1 | (2 << 24),
        0x800F_0800,
        0x80E4_0000,
    ];
    let lit = sm::parse(&pixel_shader(
        &[
            ("AmbientColor", 1, 1),
            ("PSLightColor", 3, 1),
            ("ShadowMap", 6, 1),
        ],
        &body,
    ))
    .unwrap();
    assert_eq!(wgsl::game_shadow_sampler(&lit), Some(6));
    let link = wgsl::Link {
        inputs: Vec::new(),
        varyings: Vec::new(),
        centroid: Vec::new(),
        clip: wgsl::Clip::Off,
        count: false,
        fixed: true,
        storage: false,
    };
    let one = wgsl::convert_with_sun(&lit, &link, true, false).unwrap();
    let both = wgsl::convert_with_sun(&lit, &link, false, false).unwrap();
    assert!(
        one.contains("mix(fixup(textureSampleBias(t6, s6")
            && one.contains("vec4<f32>(1.0), sun_chars)"),
        "{one}"
    );
    assert!(
        both.contains("(t6, s6") && !both.contains("sun_chars)"),
        "{both}"
    );
    for src in [&one, &both] {
        let module = naga::front::wgsl::parse_str(src)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{e:?}"));
    }
}

/// A character's own lit draws take the characters' allowance, pixel- or vertex-lit alike; others
/// none. The allowance follows the step along the sun's rays, within its floor and ceiling.
#[test]
fn a_characters_own_draws_take_the_allowance_sized_by_the_step_and_the_sun() {
    for (text, skinned) in [
        (lookup_wgsl(true), true),
        (lookup_wgsl_vertex(true), true),
        (lookup_wgsl(false), false),
        (lookup_wgsl_vertex(false), false),
    ] {
        let flag = if skinned { "1.0" } else { "0.0" };
        assert!(
            text.contains(&format!("const SL_SKIN: f32 = {flag};")),
            "{skinned}"
        );
    }
    // 6 units under a 70-degree sun: 17.5 along the rays.
    let flat = 70f64.to_radians().cos();
    assert!((skin_allowance(6.0, flat) - 6.0 / flat).abs() < 1e-9);
    assert_eq!(skin_allowance(1.0, 0.6), SKIN_RECEIVER_BIAS);
    assert_eq!(skin_allowance(200.0, 0.05), SKIN_ALLOW_MAX);
}

/// A skinned geometry's bones' spheres: a vertex counts for a bone only where its weight is
/// above 0; posed, each sphere moves with its bone's rows and one sphere holds them all; a
/// bone past the palette, none.
#[test]
fn a_skinned_geometrys_sphere_follows_its_bones() {
    let v = |p: [f32; 3], idx: [u8; 4], w: [f32; 4]| (p, idx, w);
    let spheres = skin_spheres(&[
        v([0.0, 0.0, 0.0], [0, 1, 7, 7], [1.0, 0.0, 0.0, 0.0]),
        v([0.0, 0.0, 10.0], [0, 1, 7, 7], [1.0, 0.0, 0.0, 0.0]),
        v([0.0, 0.0, 20.0], [0, 1, 7, 7], [0.0, 1.0, 0.0, 0.0]),
        v([0.0, 0.0, 30.0], [0, 1, 7, 7], [0.0, 1.0, 0.0, 0.0]),
    ])
    .unwrap();
    // Byte 7 (weight 0 everywhere) is no bone of it.
    assert_eq!(spheres.len(), 2);
    assert_eq!(spheres[0], (0, [0.0, 0.0, 5.0], 5.0));
    assert_eq!(spheres[1], (3, [0.0, 0.0, 25.0], 5.0));
    let rows = |t: [f32; 3]| {
        [
            1.0, 0.0, 0.0, t[0], 0.0, 1.0, 0.0, t[1], 0.0, 0.0, 1.0, t[2],
        ]
    };
    let mut regs = vec![0.0f32; 4 * 4];
    regs.extend(rows([0.0, 0.0, 0.0]));
    regs.extend(rows([0.0, 100.0, 0.0]));
    let bytes: Vec<u8> = regs.iter().flat_map(|f| f.to_le_bytes()).collect();
    let (c, r) = skin_bounds(&spheres, &bytes, 4, 6).unwrap();
    // The lower bone's sphere at (0, 0, 5), the upper one's moved to (0, 100, 25): both inside.
    for (p, pr) in [([0.0, 0.0, 5.0], 5.0), ([0.0, 100.0, 25.0], 5.0)] {
        let d: f64 = (0..3)
            .map(|k| (p[k] - c[k]) * (p[k] - c[k]))
            .sum::<f64>()
            .sqrt();
        assert!(d + pr <= r + 1e-9, "{p:?} in {c:?} {r}");
    }
    assert!(r < 60.0, "{r}");
    assert_eq!(skin_bounds(&spheres, &bytes, 4, 3), None);
}

/// A vertex-lit shader's variant (grass): its vertex shader's `DiffuseColor` times the visibility at
/// the vertex, the body run once for the place and again with the shadowed colour; valid WGSL.
#[test]
fn a_vertex_lit_shaders_variant_shadows_its_diffuse_colour() {
    use crate::sm::{self, wgsl};
    let mut body = vec![31 | (2 << 24), 0x8000_0000, 0x900F_0000];
    for k in 0..4u32 {
        body.extend([
            9 | (3 << 24),
            0xC000_0000 | (0x1_0000 << k),
            0x90E4_0000,
            0xA0E4_0009 + k,
        ]);
    }
    body.extend([1 | (2 << 24), 0xE00F_0000, 0xA0E4_0001]);
    body.extend([1 | (2 << 24), 0xE00F_0001, 0xA0E4_0006]);
    let names = [
        ("DiffuseColor", 1, 1),
        ("AmbientColor", 6, 1),
        ("ModelViewProj", 9, 4),
    ];
    let grass = sm::parse(&shader_tokens(0xFFFE_0200, &names, &body)).unwrap();
    assert_eq!(wgsl::sun_register(&grass), Some(1));
    let link = wgsl::Link {
        inputs: vec![wgsl::Input::Float(4); 16],
        varyings: Vec::new(),
        centroid: Vec::new(),
        clip: wgsl::Clip::Off,
        count: false,
        fixed: true,
        storage: false,
    };
    let src = wgsl::convert_with_sun(&grass, &link, true, false).unwrap();
    assert!(
        src.contains("(C.c[1] * vec4<f32>(vec3<f32>(sun_lit), 1.0))"),
        "{src}"
    );
    assert!(!src.contains("(C.c[6] * vec4<f32>(vec3<f32>(sun_lit)"));
    assert!(
        src.contains("sun_lit = sun_visibility_clip(o_pos);"),
        "{src}"
    );
    assert_eq!(src.matches("    body();").count(), 2);
    let module =
        naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{e:?}"));
    // A plain vertex shader has no sun.
    let plain = sm::parse(&shader_tokens(0xFFFE_0200, &names[2..], &body)).unwrap();
    assert_eq!(wgsl::sun_register(&plain), None);
}

#[test]
fn the_lookup_uniforms_have_the_shaders_layout() {
    let f = Frame::from_game(&game()).unwrap();
    let b = basis(wide(f.to_sun));
    let c = cascades_of(&f, b);
    let c: [Cascade; CASCADES] = std::array::from_fn(|k| c[k]);
    let u = lookup_uniforms(
        &view(),
        f.strength,
        &c,
        &c,
        [false, true, false, false],
        None,
        None,
        0,
        12.0,
        f.axes(),
        wide(f.position),
        8,
        2560,
        1440,
    );
    assert_eq!(u.len() as u64, LOOKUP_SIZE);
    let at = |i: usize| f32::from_le_bytes(u[4 * i..4 * i + 4].try_into().unwrap());
    assert_eq!(at(6), 2560.0);
    assert_eq!(at(11), 1.0);
    assert_eq!(at(15), FAR);
    assert_eq!(at(16), c[0].texel as f32);
    assert_eq!((at(20), at(21)), (0.0625, -0.1875));
    assert_eq!(at(23), BLEND);
    // Each cascade's thin-caster texel, 0 where none is.
    assert_eq!((at(28), at(30)), (0.0, 0.0));
    assert_eq!(at(29), (c[1].half * 2.0 / f64::from(THIN_SIZE)) as f32);
    assert_eq!(at(32), c[0].view_to_light[0][0] as f32);
    assert_eq!(at(32 + 16 * 3 + 15), 1.0);
    // No far map: its texel 0 (the lookups leave it out).
    assert_eq!(at(32 + 64 + 12), 0.0);
    // With one: its rows from this frame's view and its texel.
    let far = far_place(wide(f.position), b, Some(TEST_ANCHOR));
    let u = lookup_uniforms(
        &view(),
        f.strength,
        &c,
        &c,
        [false; CASCADES],
        Some(&far),
        None,
        0,
        12.0,
        f.axes(),
        wide(f.position),
        1,
        2560,
        1440,
    );
    let at = |i: usize| f32::from_le_bytes(u[4 * i..4 * i + 4].try_into().unwrap());
    let rows = far.view_to_light_for(f.axes(), wide(f.position));
    assert_eq!(at(32 + 64), rows[0][0] as f32);
    assert_eq!(at(32 + 64 + 11), rows[2][3] as f32);
    assert_eq!(at(32 + 64 + 12), far.texel as f32);
    assert_eq!(far.texel, 64.0);
    // No sun: the lookup is off.
    let off = lookup_uniforms(
        &view(),
        0.0,
        &c,
        &c,
        [false; CASCADES],
        None,
        None,
        0,
        12.0,
        f.axes(),
        wide(f.position),
        1,
        2560,
        1440,
    );
    assert_eq!(f32::from_le_bytes(off[44..48].try_into().unwrap()), 0.0);
}

#[test]
fn the_far_map_is_centred_on_the_camera_and_snapped() {
    let b = basis([0.6, 0.0, 0.8]);
    let a = far_place([1000.0, 2000.0, 300.0], b, Some(TEST_ANCHOR));
    assert_eq!((a.half, a.depth, a.size), (FAR_HALF, FAR_DEPTH, FAR_SIZE));
    assert_eq!(a.step, FAR_STEP_TEXELS * a.texel);
    // A step's worth less a little: the same map; a step: another.
    let moved = |d: f64| {
        far_place(
            [1000.0 + d * b[0][0], 2000.0, 300.0 + d * b[0][2]],
            b,
            Some(TEST_ANCHOR),
        )
    };
    assert!(still_good(Some(&a), &moved(10.0), false));
    assert!(!still_good(Some(&a), &moved(a.step), false));
    assert!(!still_good(Some(&a), &a, true));
    // The camera's own place is near the middle of the map (within half a step).
    let p = place_point(
        &[
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ],
        [1000.0, 2000.0, 300.0],
    );
    let m = a.world_to_light(&[
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]);
    let x = f64::from(m[0][0]) * p[0]
        + f64::from(m[0][1]) * p[1]
        + f64::from(m[0][2]) * p[2]
        + f64::from(m[0][3]);
    assert!(x.abs() <= 0.5 * a.step / a.half + 1e-6, "{x}");
}

#[test]
fn a_far_place_is_the_same_within_a_millionth_of_its_distance() {
    assert_eq!(far_slack(10_000.0), 0.05);
    assert!((far_slack(150_000.0) - 0.15).abs() < 1e-12);
    let at = |x: f64| -> World {
        [
            [1.0, 0.0, 0.0, x],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]
    };
    assert!(same_place_within(
        &at(150_000.0),
        &at(150_000.1),
        far_slack(150_000.0)
    ));
    assert!(!same_place(&at(150_000.0), &at(150_000.1)));
    assert!(!same_place_within(
        &at(150_000.0),
        &at(150_000.3),
        far_slack(150_000.0)
    ));
}

#[test]
fn the_far_map_takes_the_land_and_large_objects_not_the_sky_or_small_things() {
    let camera = [1000.0, 2000.0, 300.0];
    let at = |p: [f64; 3], scale: f64| -> World {
        [
            [scale, 0.0, 0.0, p[0]],
            [0.0, scale, 0.0, p[1]],
            [0.0, 0.0, scale, p[2]],
        ]
    };
    let far = [30_000.0, 2000.0, 0.0];
    // An LOD land block (radius 30,000): far only.
    assert!(far_casts(&at(far, 1.0), ([0.0; 3], 30_000.0), camera));
    assert!(!casts(&at(far, 1.0), ([0.0; 3], 30_000.0), camera));
    // A house (radius 1,200): both.
    assert!(far_casts(&at(far, 1.0), ([0.0; 3], 1200.0), camera));
    // A rock or a tree (radius 300): both, a cut-out too (in [`draw_maps`]).
    assert!(far_casts(&at(far, 1.0), ([0.0; 3], 300.0), camera));
    // A bush (radius 100, a texel and a half of the far map): the cascades only.
    assert!(!far_casts(&at(far, 1.0), ([0.0; 3], 100.0), camera));
    assert!(!far_casts(
        &at(far, 1.0),
        ([0.0; 3], FAR_MIN_RADIUS - 1.0),
        camera
    ));
    assert!(far_casts(&at(far, 1.0), ([0.0; 3], FAR_MIN_RADIUS), camera));
    // The sky's dome round the camera, placed at it: neither.
    assert!(!far_casts(&at(camera, 1.0), ([0.0; 3], 50_000.0), camera));
    // Larger than any land: not.
    assert!(!far_casts(&at(far, 1.0), ([0.0; 3], 200_000.0), camera));
}

#[test]
fn only_unskinned_shaders_with_a_whole_model_view_proj_cast() {
    let program = |names: &[(&str, u16, u16)]| crate::sm::Program {
        stage: crate::sm::Stage::Vertex,
        major: 3,
        minor: 0,
        ins: Vec::new(),
        constants: names
            .iter()
            .map(|&(n, index, count)| crate::sm::Constant {
                name: n.to_string(),
                set: 2,
                index,
                count,
            })
            .collect(),
        creator: None,
    };
    assert_eq!(
        model_view_proj(&program(&[("ModelViewProj", 0, 4)])),
        Some(0)
    );
    assert_eq!(
        model_view_proj(&program(&[("FogParam", 0, 1), ("ModelViewProj", 4, 4)])),
        Some(4)
    );
    assert_eq!(model_view_proj(&program(&[("ModelViewProj", 0, 3)])), None);
    assert_eq!(
        model_view_proj(&program(&[
            ("SkinModelViewProj", 0, 4),
            ("ModelViewProj", 4, 4)
        ])),
        None
    );
    assert_eq!(
        model_view_proj(&program(&[("ModelViewProj", 0, 4), ("Bones", 10, 54)])),
        None
    );
    assert_eq!(model_view_proj(&program(&[])), None);
}

/// A world point's place across map `c` along the sun's axis `axis`, in texels from the map's
/// centre.
fn texel_place(c: &Cascade, p: [f64; 3], axis: usize) -> f64 {
    (dot3(c.basis[axis], p) - c.plane(axis)) / c.texel
}

/// The part of a texel a point slid by between two maps (whole texels, the map's whole steps,
/// left out): 0 to 0.5.
fn sub_texel(slide: f64) -> f64 {
    (slide - slide.round()).abs()
}

/// Report 012's "jittery edges": far from the world's origin (Quarry Junction, about 39,000
/// units out) and with the camera walking 20,000 units, each map that takes a turned sun keeps
/// the ground round the camera in its place in its texels, to a fifth of one, as the device
/// places them ([`place_cascades`]: the anchor moves to the map's own centre at each turn).
/// Counted from the world's origin (as before), or from an anchor left where the walk began,
/// the ground slid by up to half a texel at a turn: every shadow edge in the map jumped.
#[test]
fn a_ground_point_keeps_its_place_in_its_texel_as_the_sun_turns_far_from_the_origin() {
    // A farther map's ground lies farther from its centre and its turn limit is larger (its
    // texels are larger), and the last takes the sun late (one map a frame, the nearest first):
    // its grid turns by up to 0.2 (third) and 0.43 (last) of a texel there, as a hill's shadow
    // moves. Each bound is shown to tell the rules apart: counted from the world's grid (the
    // old rule) the same walk slides the ground past it in every map (review of #813).
    let most = [0.15, 0.15, 0.3, 0.47];
    let (worst, turns) = phase_walk(false);
    let (old, _) = phase_walk(true);
    eprintln!(
        "worst slide a map {worst:.3?} of a texel, turns {turns:?}; on the world grid {old:.3?}"
    );
    for k in 0..CASCADES {
        assert!(turns[k] >= 3, "map {k} took the sun {} times", turns[k]);
        assert!(
            worst[k] < most[k],
            "a ground point slid {worst:?} of a texel"
        );
        assert!(old[k] > most[k], "the old rule within the bound: {old:?}");
    }
}

/// The walk of [`a_ground_point_keeps_its_place_in_its_texel_as_the_sun_turns_far_from_the_origin`]:
/// the worst part of a texel a ground point slid by at a turn, and the turns, a map; with
/// `world_grid`, every map anchored on the world's grid (as before the anchors).
fn phase_walk(world_grid: bool) -> ([f64; CASCADES], [usize; CASCADES]) {
    let s = splits(view().near, FAR);
    // Looking east, level: right (south), up, ahead (east).
    let axes = [[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]];
    let mut keep = [SunKeep::default(); CASCADES];
    let mut anchors = [None; CASCADES];
    let mut drawn: [Option<Cascade>; CASCADES] = [None; CASCADES];
    // 012's sun, 23 degrees up, turning about the vertical by uneven steps a frame (about one
    // to two of the nearest map's turn limits).
    let steps = [0.0021f64, 0.0037, 0.0029, 0.0051, 0.0024];
    let mut azimuth = 200.0f64;
    let (mut worst, mut turns) = ([0.0f64; CASCADES], [0usize; CASCADES]);
    for frame in 0..400 {
        let position = [-36000.0 + 50.0 * frame as f64, 16000.0, 5700.0];
        let (a, h) = (azimuth.to_radians(), 23f64.to_radians());
        let to_sun = [
            (h.cos() * a.cos()) as f32,
            (h.cos() * a.sin()) as f32,
            h.sin() as f32,
        ];
        let sine = f64::from(to_sun[2]);
        let over: [f64; CASCADES] = std::array::from_fn(|i| {
            let b = basis(keep[i].direction(to_sun));
            let texel = place(i, frustum(), s[i], s[i + 1], axes, position, b, None).texel;
            keep[i]
                .turn(to_sun)
                .map_or(f64::INFINITY, |t| t / turn_limit(texel, sine))
        });
        let turned = sun_turns(over);
        for (k, kp) in keep.iter_mut().enumerate() {
            if turned[k] {
                kp.take(to_sun);
            }
        }
        let now = place_cascades(
            frustum(),
            &s,
            axes,
            position,
            &keep,
            to_sun,
            turned,
            // No map drawn before: each turn anchors on the world's grid, and an anchor on it
            // kept between turns is the world's grid too.
            if world_grid {
                &[None; CASCADES]
            } else {
                &drawn
            },
            &mut anchors,
        );
        for k in 0..CASCADES {
            if let (true, Some(before)) = (turned[k], drawn[k].as_ref()) {
                // Ground points the map shows: in its slice of the view, across the view.
                let (zn, zf) = (f64::from(s[k]), f64::from(s[k + 1]));
                for f in [0.25, 0.5, 0.75] {
                    for side in [-0.5, 0.0, 0.5] {
                        let ahead = zn + f * (zf - zn);
                        let p = [
                            position[0] + ahead,
                            position[1] + side * ahead,
                            position[2] - 170.0,
                        ];
                        for axis in 0..2 {
                            let slide =
                                texel_place(&now[k], p, axis) - texel_place(before, p, axis);
                            worst[k] = worst[k].max(sub_texel(slide));
                        }
                    }
                }
                turns[k] += 1;
            }
            if !still_good(drawn[k].as_ref(), &now[k], turned[k]) {
                drawn[k] = Some(now[k]);
            }
        }
        azimuth += steps[frame % steps.len()];
    }
    (worst, turns)
}

/// The far map keeps the same rule across its turns (review of #813): ground near the camera
/// keeps its place in its texels, to a tenth of one, when the far map is placed for a turned
/// sun counting from the centre of the map before; counted from the world's grid it slides by
/// more at some turn, 39,000 units from the origin.
#[test]
fn the_far_map_keeps_the_ground_in_its_texels_across_a_turn() {
    let mut azimuth = 200.0f64;
    let (mut worst, mut old) = (0.0f64, 0.0f64);
    let mut before = None::<Cascade>;
    let mut grid_before = None::<Cascade>;
    for turn in 0..12 {
        let position = [-36000.0 + 700.0 * f64::from(turn), 16000.0, 5700.0];
        let (a, h) = (azimuth.to_radians(), 23f64.to_radians());
        let b = basis([h.cos() * a.cos(), h.cos() * a.sin(), h.sin()]);
        let anchor = next_anchor(true, before.as_ref(), before.map(|c| c.anchor));
        let now = far_place(position, b, anchor);
        let grid = far_place(position, b, None);
        if let (Some(was), Some(was_grid)) = (before, grid_before) {
            for dx in [-1000.0, 0.0, 1000.0] {
                for dy in [-1000.0, 0.0, 1000.0] {
                    let p = [position[0] + dx, position[1] + dy, position[2] - 170.0];
                    for axis in 0..2 {
                        let s = texel_place(&now, p, axis) - texel_place(&was, p, axis);
                        worst = worst.max(sub_texel(s));
                        let s = texel_place(&grid, p, axis) - texel_place(&was_grid, p, axis);
                        old = old.max(sub_texel(s));
                    }
                }
            }
        }
        before = Some(now);
        grid_before = Some(grid);
        azimuth += [0.011, 0.017, 0.013][turn as usize % 3];
    }
    eprintln!(
        "the far map's worst slide at a turn {worst:.3} of a texel, on the world grid {old:.3}"
    );
    assert!(worst < 0.1, "{worst}");
    assert!(old > 0.1, "{old}");
}

/// The anchor rule itself: kept between turns, the drawn map's centre at a turn, none before
/// the first map.
#[test]
fn a_map_anchors_at_its_own_centre_when_it_takes_a_new_sun() {
    let b = basis(wide(game().to_sun.expect("a sun")));
    let c = far_place([-36000.0, 16000.0, 5700.0], b, Some([100.0, 200.0, 300.0]));
    assert_eq!(
        next_anchor(false, Some(&c), Some([1.0, 2.0, 3.0])),
        Some([1.0, 2.0, 3.0])
    );
    assert_eq!(
        next_anchor(true, Some(&c), Some([1.0, 2.0, 3.0])),
        Some(c.centre())
    );
    assert_eq!(next_anchor(true, None, Some([1.0, 2.0, 3.0])), None);
    // The centre is the anchor moved by the whole steps: the plane through it along each axis.
    let centre = c.centre();
    for k in 0..3 {
        assert!((dot3(c.basis[k], centre) - c.plane(k)).abs() < 1e-6);
    }
    // A map placed from its own centre has no steps; one counted from an anchor a step away
    // along the sun's first axis has one.
    let own = far_place(centre, b, Some(centre));
    assert_eq!(own.origin, [0, 0, 0]);
    let step_off: [f64; 3] = std::array::from_fn(|i| centre[i] - c.step * b[0][i]);
    assert_eq!(far_place(centre, b, Some(step_off)).origin, [1, 0, 0]);
}

/// Report 012: a kept caster not drawn for its grace is let go although not wholly in view
/// only when the game drew other ranges of its buffers this frame and its sphere reaches into
/// the view or the camera stands inside it.
#[test]
fn a_segment_is_gone_only_while_its_buffers_are_drawn_and_it_is_round_or_before_the_camera() {
    let f = frustum();
    let (near, far) = (10.0, 100_000.0);
    // Centre in view, the sphere across the right edge (x = 0.77 of the depth: 384 at 500).
    let edge = [360.0, 0.0, 500.0];
    assert!(!wholly_in_view(f, edge, 50.0, near, far));
    assert!(segment_gone(f, edge, 50.0, near, far, true));
    assert!(
        !segment_gone(f, edge, 50.0, near, far, false),
        "its buffers not drawn"
    );
    // Round the camera (behind it, the camera inside the sphere).
    assert!(segment_gone(f, [0.0, 0.0, -100.0], 400.0, near, far, true));
    // Review of #844: its centre out of view (the cell beside the player's), its sphere
    // reaching in (51 from the edge's plane, radius 100): gone.
    let beside = [450.0, 0.0, 500.0];
    assert!(!partly_in_view(f, beside, 0.0, near, far));
    assert!(segment_gone(f, beside, 100.0, near, far, true));
    // ... and one ahead deeper than the cascades reach (the view's far plane counts).
    assert!(segment_gone(
        f,
        [0.0, 0.0, 15_000.0],
        2_900.0,
        near,
        far,
        true
    ));
    // Its sphere wholly out of view and the camera outside it: kept (culled, not gone).
    assert!(!segment_gone(
        f,
        [600.0, 0.0, 500.0],
        100.0,
        near,
        far,
        true
    ));
    assert!(!segment_gone(f, [0.0, 0.0, -500.0], 100.0, near, far, true));
}

/// Review of #844: a pair of buffers counts as drawing other ranges only when a different range
/// of it was drawn, not another copy of the same range at another place.
#[test]
fn only_a_different_range_of_the_buffers_counts_as_another_drawn() {
    let key = |start: u32| GeoKey {
        pipe: 1,
        streams: [(7, 0, 3); 8],
        index: (9, 2),
        start,
        count: 10,
        base_vertex: 0,
    };
    let mut drawn = RangesDrawn::default();
    drawn.insert(&key(0));
    drawn.insert(&key(0));
    assert!(!drawn.others(&key(0)), "a copy of the same range");
    assert!(drawn.others(&key(30)), "another range of the same buffers");
    let other_buffers = GeoKey {
        index: (10, 2),
        ..key(30)
    };
    assert!(!drawn.others(&other_buffers), "other buffers");
    drawn.insert(&key(30));
    assert!(drawn.others(&key(0)));
    // The upload counts and the pipeline do not part a range from its buffers' others.
    let rewritten = GeoKey {
        pipe: 2,
        streams: [(7, 0, 4); 8],
        index: (9, 5),
        ..key(60)
    };
    assert!(drawn.others(&rewritten));
}

/// Review of #817: a character (or a moving cut-out) whose shadow cannot reach where a cascade
/// is read is not drawn into it: the first cascade always; the last only from the second
/// last's blend band on (less four of its texels along the ground), counting the caster's far
/// side, its feet up to SHADOW_REACH over the ground (review of #843), and as far
/// again as its height throws a shadow (a low sun throws it farther: drawn from nearer).
#[test]
fn a_shadow_too_near_for_a_cascade_is_not_drawn_into_it() {
    let s = splits(view().near, FAR);
    let axes = [[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]];
    let position = [0.0, 0.0, 100.0];
    let b = basis([0.6, 0.0, 0.8]);
    let cascades: [Cascade; CASCADES] =
        std::array::from_fn(|i| place(i, frustum(), s[i], s[i + 1], axes, position, b, None));
    let last = CASCADES - 1;
    let band = f64::from(BLEND) * f64::from(s[last] - s[last - 1]);
    let start_at = |sine: f64| f64::from(s[last]) - band - 4.0 * cascades[last].texel / sine;
    let start = start_at(0.8);
    // A character 60 across (radius 60, 120 high) straight ahead at view depth `x`, its feet
    // up to SHADOW_REACH over the ground its shadow falls on.
    let high = ShadowDepth {
        position,
        ahead: axes[2],
        sine: 0.8,
    };
    let reach = 60.0 + (120.0 + SHADOW_REACH) / 0.8;
    assert!(start - reach > 1.0, "{start} {reach}");
    let at = |x: f64| [x, 0.0, 100.0];
    assert!((high.deepest(at(1000.0), 60.0) - (1000.0 + reach)).abs() < 1e-9);
    assert!(!shadow_reaches_cascade(
        last,
        high.deepest(at(start - reach - 1.0), 60.0),
        0.8,
        &cascades
    ));
    assert!(shadow_reaches_cascade(
        last,
        high.deepest(at(start - reach + 1.0), 60.0),
        0.8,
        &cascades
    ));
    for k in 0..CASCADES {
        assert!(shadow_reaches_cascade(
            k,
            high.deepest(at(f64::from(s[k + 1])), 60.0),
            0.8,
            &cascades
        ));
    }
    // Every cascade but the last takes a character even at the camera.
    for k in 0..last {
        assert!(shadow_reaches_cascade(
            k,
            high.deepest(at(1.0), 60.0),
            0.8,
            &cascades
        ));
    }
    // Review of #843: a sniper (radius 60) on a roof 600 over the street 1,000 ahead, the sun
    // at 30 degrees behind the camera: its shadow's tip falls (600 + 120) cot 30 farther on.
    let thirty = ShadowDepth { sine: 0.5, ..high };
    let tip = 1000.0 + 60.0 + 720.0 * (3f64).sqrt();
    assert!(thirty.deepest(at(1000.0), 60.0) >= tip);
    // ... and a flag 600 up on its pole (radius 50) as deep as SHADOW_REACH lets it fall.
    for (sine, drop) in [(0.8, 600.0), (0.5, SHADOW_REACH), (0.17, 1000.0)] {
        let d = ShadowDepth { sine, ..high };
        let cot = (1.0 - sine * sine).sqrt() / sine;
        assert!(d.deepest(at(500.0), 50.0) >= 500.0 + 50.0 + (drop + 100.0) * cot);
    }
    // A low sun: the same character nearer still reaches the last cascade.
    let low = ShadowDepth { sine: 0.1, ..high };
    assert!(shadow_reaches_cascade(
        last,
        low.deepest(at(start - reach - 1.0), 60.0),
        0.1,
        &cascades
    ));
    // Review of #843: the lookups' four texels stretch along the ground by 1 / sine: a shadow
    // just past the low sun's start is read from the last cascade, just before it is not.
    let low_start = start_at(0.25);
    assert!(low_start < start - 1.0);
    assert!(shadow_reaches_cascade(
        last,
        low_start + 0.5,
        0.25,
        &cascades
    ));
    assert!(!shadow_reaches_cascade(
        last,
        low_start - 0.5,
        0.25,
        &cascades
    ));
    // Under the lowest sun that casts, MIN_SUN_HEIGHT.
    let flat = ShadowDepth { sine: 0.0, ..high };
    let huge = flat.deepest(at(0.0), 5000.0);
    let lowest = f64::from(MIN_SUN_HEIGHT);
    assert!((huge - (5000.0 + (10000.0 + SHADOW_REACH) / lowest)).abs() < 1e-6);
}
