//! Tests for `scene_light`.

use super::*;

fn params() -> Params {
    // A 75-degree horizontal view at 16:9, the game's near and far of about 10 and 350,000.
    let r = (37.5f32).to_radians().tan();
    let t = r * 9.0 / 16.0;
    Params {
        near: 10.0,
        far: 350_000.0,
        left: -r,
        right: r,
        bottom: -t,
        top: t,
        sun: [0.0, 1.0, 0.0],
        shadow: 0.5,
        strength: STRENGTH,
    }
}

/// Direct3D's projection of a view distance, the inverse of [`linear_depth`].
fn project(z: f32, n: f32, f: f32) -> f32 {
    f / (f - n) * (1.0 - n / z)
}

#[test]
fn depth_is_made_linear_as_the_projection_made_it() {
    for z in [10.0, 11.0, 100.0, 1234.5, 20_000.0] {
        let d = project(z, 10.0, 350_000.0);
        let back = linear_depth(d, 10.0, 350_000.0);
        assert!((back - z).abs() / z < 2e-3, "{z}: {back}");
    }
    assert!((linear_depth(0.0, 10.0, 350_000.0) - 10.0).abs() < 1e-3);
    assert!((linear_depth(1.0, 10.0, 350_000.0) - 350_000.0).abs() < 1.0);
}

#[test]
fn a_view_point_goes_back_to_its_pixel() {
    let p = params();
    let (w, h) = (2560.0, 1440.0);
    for xy in [[0.5, 0.5], [1280.5, 720.5], [2559.5, 3.5], [100.25, 1439.5]] {
        let v = view_at(&p, xy, 500.0, w, h);
        let back = pixel_of(&p, v, w, h);
        assert!((back[0] - xy[0]).abs() < 1e-2 && (back[1] - xy[1]).abs() < 1e-2);
    }
    // The top-left pixel is up and left of the view axis, the centre on it.
    let tl = view_at(&p, [0.0, 0.0], 100.0, w, h);
    assert!(tl[0] < 0.0 && tl[1] > 0.0);
    let c = view_at(&p, [1280.0, 720.0], 100.0, w, h);
    assert!(c[0].abs() < 1e-3 && c[1].abs() < 1e-3 && c[2] == 100.0);
}

#[test]
fn the_pattern_is_the_4x4_bayer_matrix() {
    let rows = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    for (y, row) in rows.iter().enumerate() {
        for (x, v) in row.iter().enumerate() {
            assert_eq!(bayer(x as i32, y as i32), *v, "{x} {y}");
            assert_eq!(bayer(x as i32 + 4, y as i32 - 8), *v);
        }
    }
}

#[test]
fn it_fades_out_with_distance() {
    assert_eq!(fade(0.0), 1.0);
    assert_eq!(fade(FADE_FROM), 1.0);
    assert_eq!(fade(FADE_TO), 0.0);
    assert_eq!(fade(1e6), 0.0);
    let mid = fade((FADE_FROM + FADE_TO) / 2.0);
    assert!((mid - 0.5).abs() < 1e-4);
}

fn game() -> GameView {
    GameView {
        frustum: [-0.77, 0.77, 0.43, -0.43, 10.0, 350_000.0],
        ortho: false,
        // Looking along the world's +y: forward (0, 1, 0), up (0, 0, 1), right (1, 0, 0) as
        // the rotation's columns.
        rotate: [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        position: [0.0; 3],
        // The sun in front of the camera, high up.
        to_sun: Some([0.0, 1.0, 1.0]),
        sun_colour: [1.0, 0.9, 0.8],
        interior: false,
        world: 0,
    }
}

#[test]
fn the_sun_goes_into_view_space() {
    let p = Params::from_game(&game()).unwrap();
    let s = std::f32::consts::FRAC_1_SQRT_2;
    assert!((p.sun[0]).abs() < 1e-6, "{:?}", p.sun);
    assert!(
        (p.sun[1] - s).abs() < 1e-6 && (p.sun[2] - s).abs() < 1e-6,
        "{:?}",
        p.sun
    );
    assert!((p.left, p.right, p.top, p.bottom) == (-0.77, 0.77, 0.43, -0.43));
    assert!(p.shadow > 0.0 && p.shadow <= SHADOW_STRENGTH);
    // Indoors, at night (the sun below the horizon) or with a dark sun: no sun.
    for g in [
        GameView {
            interior: true,
            ..game()
        },
        GameView {
            to_sun: Some([0.0, 0.0, -1.0]),
            ..game()
        },
        GameView {
            sun_colour: [0.0; 3],
            ..game()
        },
        GameView {
            to_sun: None,
            ..game()
        },
    ] {
        assert_eq!(Params::from_game(&g).unwrap().shadow, 0.0, "{g:?}");
    }
    // A camera it cannot use.
    for g in [
        GameView {
            ortho: true,
            ..game()
        },
        GameView {
            frustum: [0.77, -0.77, 0.43, -0.43, 10.0, 350_000.0],
            ..game()
        },
        GameView {
            frustum: [-0.77, 0.77, 0.43, -0.43, 0.0, 350_000.0],
            ..game()
        },
        GameView {
            frustum: [-0.77, 0.77, 0.43, -0.43, 10.0, f32::NAN],
            ..game()
        },
    ] {
        assert_eq!(Params::from_game(&g), None, "{g:?}");
    }
}

#[test]
fn the_words_carry_the_parameters() {
    let p = Params::from_game(&game()).unwrap();
    assert_eq!(Params::from_words(&p.to_words()), Some(p));
    assert_eq!(Params::from_words(&[0; 16]), None);
    assert_eq!(Params::from_words(&p.to_words()[..15]), None);
    let mut w = p.to_words();
    w[9] = 2.0f32.to_bits();
    assert_eq!(Params::from_words(&w), None);
    // The strength: the game's default from the game; a chosen one carried; one out of range
    // refused; none (0, a recording from before it was carried) the default.
    assert_eq!(p.strength, STRENGTH);
    let chosen = Params { strength: 0.9, ..p };
    assert_eq!(Params::from_words(&chosen.to_words()), Some(chosen));
    for bad in [0.05f32, 1.5, f32::NAN] {
        let mut w = p.to_words();
        w[10] = bad.to_bits();
        assert_eq!(Params::from_words(&w), None, "{bad}");
    }
    let mut w = p.to_words();
    w[10] = 0;
    assert_eq!(Params::from_words(&w).map(|p| p.strength), Some(STRENGTH));
}

#[test]
fn a_chosen_strength_is_kept_in_its_range() {
    assert!(STRENGTH_RANGE.contains(&STRENGTH));
    assert_eq!(clamp_strength(0.85), 0.85);
    assert_eq!(clamp_strength(0.0), 0.1);
    assert_eq!(clamp_strength(-3.0), 0.1);
    assert_eq!(clamp_strength(7.0), 1.0);
    assert_eq!(clamp_strength(f32::INFINITY), 1.0);
    assert_eq!(clamp_strength(f32::NAN), STRENGTH);
}

/// The uniform block carries the strength after the sun (the shaders' `p.tune.x`).
#[test]
fn the_uniforms_carry_the_strength() {
    let p = Params {
        strength: 0.85,
        ..params()
    };
    let bytes = p.uniform_bytes(64, 32);
    assert_eq!(bytes.len(), 64);
    assert_eq!(bytes[48..52], 0.85f32.to_le_bytes());
    assert!(shader(Stage::Occlusion, false).contains("fade * p.tune.x"));
}

#[test]
fn its_state_is_no_direct3d_transform() {
    // D3DTS_VIEW 2, D3DTS_PROJECTION 3, D3DTS_TEXTURE0..7 16..23, D3DTS_WORLDMATRIX(n) 256..511.
    const { assert!(STATE > 511) };
    assert_eq!(&STATE.to_le_bytes(), b"NVAO");
    const { assert!(SWITCH_STATE > 511) };
    assert_eq!(&SWITCH_STATE.to_le_bytes(), b"NVLS");
    for other in [
        STATE,
        crate::sun_shadow::STATE,
        crate::sun_shadow::VIEW_STATE,
        crate::sun_shadow::BEGIN_STATE,
        crate::sun_shadow::WORLD_STATE,
    ] {
        assert_ne!(SWITCH_STATE, other);
    }
}

/// The switch's turn goes through all four from any of them and back in four presses; from
/// the original's look the first press gives all of it, the second takes the ambient
/// occlusion away, the third the sun shadows (the ambient occlusion back), the fourth the rest.
#[test]
fn the_switch_turns_through_all_four_and_back() {
    let off = Parts::default();
    let sun = Parts {
        ambient_occlusion: false,
        sun_shadows: true,
    };
    let ao = Parts {
        ambient_occlusion: true,
        sun_shadows: false,
    };
    assert_eq!(off.next(), Parts::ALL);
    assert_eq!(Parts::ALL.next(), sun);
    assert_eq!(sun.next(), ao);
    assert_eq!(ao.next(), off);
    for start in [off, sun, ao, Parts::ALL] {
        let mut seen = std::collections::HashSet::new();
        let mut p = start;
        for _ in 0..4 {
            seen.insert(p);
            p = p.next();
        }
        assert_eq!(p, start);
        assert_eq!(seen.len(), 4, "{start:?}");
    }
    let notes: std::collections::HashSet<&str> = [off, sun, ao, Parts::ALL].map(Parts::note).into();
    assert_eq!(notes.len(), 4);
    assert_eq!(off.note(), "New lighting: off");
}

/// The switch's words carry the parts in the first word and nothing else; words with another
/// bit, something after the first or not 16 of them are no switch's.
#[test]
fn the_switch_words_carry_the_parts() {
    for bits in 0..4u8 {
        let p = Parts::of_bits(bits);
        let w = p.to_words();
        assert_eq!(w[0], u32::from(bits));
        assert!(w[1..].iter().all(|&v| v == 0));
        assert_eq!(Parts::from_words(&w), Some(p));
    }
    let mut w = Parts::ALL.to_words();
    w[0] = 4;
    assert_eq!(Parts::from_words(&w), None);
    let mut w = Parts::ALL.to_words();
    w[15] = 1;
    assert_eq!(Parts::from_words(&w), None);
    assert_eq!(Parts::from_words(&Parts::ALL.to_words()[..15]), None);
}

/// The F12 report names the parts its picture was drawn with, one line; the real Direct3D 9
/// has none.
#[test]
fn the_report_names_the_pictures_new_lighting() {
    let sun = Parts {
        ambient_occlusion: false,
        sun_shadows: true,
    };
    assert_eq!(
        place_line(Some(sun)),
        "new lighting in the picture: sun shadows on, ambient occlusion off (Shift+F11 switches them)\n"
    );
    assert!(place_line(Some(Parts::ALL)).contains("sun shadows on, ambient occlusion on"));
    assert!(place_line(Some(Parts::default())).contains("sun shadows off, ambient occlusion off"));
    assert_eq!(
        place_line(None),
        "new lighting in the picture: none (Direct3D 9 draws)\n"
    );
    for p in [None, Some(sun), Some(Parts::ALL)] {
        assert_eq!(place_line(p).trim_end().lines().count(), 1);
    }
}

/// The full-resolution step's pipeline is keyed by the scene's samples (multisampled depth
/// from two on) and format; the half-resolution textures by the scene's size halved, rounded
/// up.
#[test]
fn the_steps_needs_follow_the_scenes_target() {
    let f = wgpu::TextureFormat::Rgba8Unorm;
    assert_eq!(key_of(f, 1), (false, f, 1));
    assert_eq!(key_of(f, 4), (true, f, 4));
    assert!(key_of(f, 2).0);
    assert_eq!(half_size(1920, 1080), (960, 540));
    assert_eq!(half_size(1281, 721), (641, 361));
}

/// Not allowed (the real Direct3D 9, a test run): the key switches nothing. Allowed, it turns
/// the parts wanted from the run's choice; what the frames draw changes only at a `Present`
/// (`switch_due`, tested where the platform records it).
#[test]
fn the_key_switches_only_when_allowed() {
    let _switch = SWITCH_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    forbid_switch();
    assert!(!switchable());
    assert_eq!(switch_key(), None);
    assert_eq!(wanted(), Parts::default());
    let sun = Parts {
        ambient_occlusion: false,
        sun_shadows: true,
    };
    allow_switch(sun);
    assert!(switchable());
    assert_eq!(wanted(), sun, "the run's choice until the first switch");
    assert_eq!(switch_key(), Some(sun.next()));
    assert_eq!(wanted(), sun.next());
    assert_eq!(switch_key(), Some(sun.next().next()));
    forbid_switch();
    assert_eq!(switch_key(), None);
    assert!(!switchable());
}

/// Both steps' WGSL, for both depth kinds, read and validated as wgpu reads them.
#[test]
fn the_shaders_are_valid_wgsl() {
    for stage in [Stage::Depth, Stage::Occlusion, Stage::Apply] {
        for ms in [false, true] {
            let src = shader(stage, ms);
            let module = naga::front::wgsl::parse_str(&src)
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{stage:?} ms {ms}: {e:?}"));
        }
    }
}
