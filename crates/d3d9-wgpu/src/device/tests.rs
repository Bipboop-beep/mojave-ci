//! Tests for `device`.

use super::*;
use wgpu::TextureFormat as F;

#[test]
fn exit_waits_for_the_last_queue_job_without_a_render_thread() {
    use std::sync::mpsc;
    use std::time::Duration;

    let pp = PresentParameters::from_words(&[4, 4, d3dfmt::A8R8G8B8]);
    let Ok(device) = Device::new(Output::Offscreen, 0, &pp, &[1], 0, None) else {
        eprintln!("no GPU adapter: skipping the queue test");
        return;
    };
    let submitter = Submitter::new(device.queue.clone());
    let (started, running) = mpsc::channel();
    let (release, gate) = mpsc::channel();
    let limit = Duration::from_secs(10);
    submitter.send(Box::new(move |_| {
        started.send(()).unwrap();
        gate.recv_timeout(limit).unwrap();
    }));
    running.recv_timeout(limit).unwrap();
    let drained = drain_queues_at_exit(Duration::ZERO);
    release.send(()).unwrap();
    assert!(!drained);
    assert!(drain_queues_at_exit(limit));
    assert!(submitter.idle());
}

/// Both blocks' setters (the Direct3D 9 side's and the native side's packets) share one match
/// for a render or sampler state's change, so the native world draw warns of the states not
/// provided as the Direct3D 9 side does (review of #1264), with the same marks.
#[test]
fn both_blocks_mark_and_warn_of_a_state_change_alike() {
    let mut b = Block::new(true);
    b.header_dirty = [false; 2];
    let fog = "D3DRS_FOGENABLE (fixed-function fog) is not provided";
    assert_eq!(render_state_changed(&mut b, rs::FOGENABLE, 1), Some(fog));
    assert_eq!(render_state_changed(&mut b, rs::FOGENABLE, 0), None);
    assert!(render_state_changed(&mut b, rs::SRGBWRITEENABLE, 1).is_some());
    assert!(render_state_changed(&mut b, rs::FILLMODE, 2).is_some());
    assert_eq!(render_state_changed(&mut b, rs::FILLMODE, 3), None);
    assert_eq!(b.header_dirty, [false; 2], "no mark for those");
    assert_eq!(render_state_changed(&mut b, rs::ALPHAREF, 7), None);
    assert_eq!(
        b.header_dirty,
        [false, true],
        "the pixel block's alpha test"
    );
    assert_eq!(render_state_changed(&mut b, rs::CLIPPLANEENABLE, 1), None);
    assert_eq!(
        b.header_dirty,
        [true, true],
        "the vertex block's clip planes"
    );
    let gen = b.tex_gen;
    b.slot_keys[3] = [0; 2];
    assert!(sampler_state_changed(&mut b, 3, state::ss::SRGBTEXTURE, 1).is_some());
    assert_eq!((b.tex_gen, b.slot_keys[3]), (gen + 1, [NO_KEY; 2]));
    b.header_dirty = [false; 2];
    assert_eq!(
        sampler_state_changed(&mut b, 17, state::ss::MIPMAPLODBIAS, 1),
        None
    );
    assert_eq!(b.header_dirty, [true, false], "a vertex sampler's LOD bias");
}

/// Depth stand-ins idle for more than [`DEPTH_PART_IDLE`] presents go, those used within it
/// stay (a stand-in used at the present before is kept, one used exactly the limit ago too).
#[test]
fn idle_depth_stand_ins_are_let_go() {
    let mut map: Map<(u64, u32, u32), (&str, u64)> = Map::default();
    map.insert((1, 64, 64), ("every frame", 999));
    map.insert((1, 300, 200), ("at the limit", 1000 - DEPTH_PART_IDLE));
    map.insert((1, 301, 200), ("past it", 999 - DEPTH_PART_IDLE));
    map.insert((2, 32, 32), ("long ago", 0));
    sweep_idle(&mut map, 1000, DEPTH_PART_IDLE);
    let mut kept: Vec<&str> = map.values().map(|(v, _)| *v).collect();
    kept.sort_unstable();
    assert_eq!(kept, ["at the limit", "every frame"]);
    // A run's first presents: nothing is older than the run.
    map.insert((3, 8, 8), ("new", 5));
    sweep_idle(&mut map, 5, DEPTH_PART_IDLE);
    assert!(map.values().any(|(v, _)| *v == "new"));
}

/// A batch's command buffers go in as few submits as take at most [`SUBMIT_USES`] each, in
/// order; one buffer alone always goes (the encoder cut keeps it within the limit).
#[test]
fn a_batch_goes_in_submits_of_at_most_the_uses_the_driver_takes() {
    let max = SUBMIT_USES;
    assert_eq!(submit_parts(&[]), vec![]);
    assert_eq!(submit_parts(&[3]), vec![(1, 3)]);
    assert_eq!(submit_parts(&[max]), vec![(1, max)]);
    assert_eq!(submit_parts(&[max, 1]), vec![(1, max), (1, 1)]);
    assert_eq!(submit_parts(&[max - 1, 1, 1]), vec![(2, max), (1, 1)]);
    assert_eq!(submit_parts(&[max / 2, max / 2]), vec![(2, max)]);
    assert_eq!(
        submit_parts(&[max / 2 + 1, max / 2]),
        vec![(1, max / 2 + 1), (1, max / 2)]
    );
    assert_eq!(submit_parts(&[100; 12]), vec![(5, 500), (5, 500), (2, 200)]);
    assert_eq!(submit_parts(&[max + 9, 2]), vec![(1, max + 9), (1, 2)]);
    assert_eq!(submit_parts(&[0, 0, max, 0]), vec![(4, max)]);
    assert_eq!(SPLIT_USES, SUBMIT_USES, "an encoder alone fits in a submit");
}

/// A lit draw is shadowed at one stage: its pixel shader when that reads the sun's colour,
/// else its vertex shader (grass); a pair whose shaders both read it never twice.
#[test]
fn a_lit_draw_is_shadowed_at_one_stage_the_pixel_shader_first() {
    assert_eq!(sun_stages(true, true), (false, true));
    assert_eq!(sun_stages(false, true), (false, true));
    assert_eq!(sun_stages(true, false), (true, false));
    assert_eq!(sun_stages(false, false), (false, false));
}

/// The list records whether a plane was on, not only how the adapter cut: the clip
/// distances every draw takes where the adapter has them write 0 with no plane on, so a list
/// written there predicts the right pipelines on an adapter without them (Direct3D 12).
#[test]
fn the_list_records_a_plane_on_whatever_cuts_it() {
    use wgsl::Clip;
    assert_eq!(clip_code(Clip::Distances, false), 0);
    assert_eq!(clip_code(Clip::Distances, true), 1);
    assert_eq!(clip_code(Clip::Off, false), 0);
    assert_eq!(clip_code(Clip::Discard { per_sample: false }, true), 2);
    assert_eq!(clip_code(Clip::Discard { per_sample: true }, true), 3);
}

/// The first-use gate's counts: the pipeline work a present held (pipelines made on its draws,
/// with their modules, and listed ones made ahead), the most in one present and where, the
/// presents over 20 ms, the pipelines over 1 ms; a present with none counts nothing.
#[test]
fn the_pipeline_work_each_present_held_is_counted_for_the_gate() {
    let ms = std::time::Duration::from_millis;
    let mut m = Made::default();
    m.add_pipeline(ms(10), ms(12));
    m.add_pipeline(ms(9), ms(12));
    m.end_present(5);
    m.add_pipeline(ms(0), std::time::Duration::from_micros(500));
    m.end_present(6);
    m.work += ms(21);
    m.end_present(7);
    m.end_present(8);
    assert_eq!(m.worst_work, ms(24));
    assert_eq!(m.worst_at, 5);
    assert_eq!(m.work_over_20ms, 2, "presents 5 and 7");
    assert_eq!(m.over_1ms, 2, "the two 12 ms pipelines");
    assert_eq!(m.work, std::time::Duration::ZERO);
    assert_eq!(m.pipelines, 3);
}

/// A render target and its depth surface, asked for 8x apart, get the same count: the
/// largest that both (and the rest of the game's multisampled formats and the occlusion
/// count's target) support.
#[test]
fn a_target_and_its_depth_surface_get_one_sample_count() {
    // Colour 8x, depth only up to 4x.
    let depth_4x = |f: F, c: u32| !(f == F::Depth24PlusStencil8 && c > 4);
    assert_eq!(common_sample_count(F::Bgra8Unorm, 8, depth_4x), 4);
    assert_eq!(common_sample_count(F::Depth24PlusStencil8, 8, depth_4x), 4);
    // The other way round: colour 4x, depth 8x.
    let colour_4x = |f: F, c: u32| !(f == F::Bgra8Unorm && c > 4);
    assert_eq!(common_sample_count(F::Bgra8Unorm, 8, colour_4x), 4);
    assert_eq!(common_sample_count(F::Depth24PlusStencil8, 8, colour_4x), 4);
    // Everything supported: as asked; nothing: one sample.
    assert_eq!(common_sample_count(F::Bgra8Unorm, 8, |_, _| true), 8);
    assert_eq!(common_sample_count(F::Bgra8Unorm, 2, |_, _| true), 2);
    assert_eq!(common_sample_count(F::Bgra8Unorm, 8, |_, c| c == 1), 1);
    // The occlusion count's 16-bit target lacks 8x: 4x, so counting still joins the pass.
    let count_4x = |f: F, c: u32| !(f == COUNT_FORMAT_16 && c > 4);
    assert_eq!(common_sample_count(F::Bgra8Unorm, 8, count_4x), 4);
}

/// The counts the machine table answers off Windows are those the device keeps as asked: a
/// count only the 16-bit float target lacks is not among them; counts the formats lack too.
#[test]
fn the_counts_answered_are_the_counts_the_device_keeps() {
    let float_4x = |f: F, c: u32| c <= 8 && !(f == F::Rgba16Float && c > 4);
    assert_eq!(kept_sample_counts(F::Bgra8Unorm, float_4x), [1, 2, 4]);
    let r16_2x = |f: F, c: u32| c <= 16 && !(f == F::R16Float && c > 2);
    assert_eq!(kept_sample_counts(F::Bgra8Unorm, r16_2x), [1, 2]);
    let all = |_: F, c: u32| [1, 2, 4, 8].contains(&c);
    assert_eq!(kept_sample_counts(F::Bgra8Unorm, all), [1, 2, 4, 8]);
}

/// The alpha test's bounds give the alphas at which the real Direct3D 9 here changes its
/// answers (`probe-1109/k-probe4.log`: the smallest alpha passing GREATER is (bound + 1) / 4096).
#[test]
fn the_alpha_bounds_are_the_measured_ones() {
    // Reference: GREATER from x = 9, 25, 266, 2049, 2306 (measured, 255 * alpha - ref =
    // +0.56030, +0.55640, +0.56006, +0.56226, +0.56201).
    for (r, from) in [
        (0, 9.0),
        (1, 25.0),
        (16, 266.0),
        (127, 2049.0),
        (143, 2306.0),
    ] {
        assert_eq!(alpha_bounds(r).0 + 1.0, from, "reference {r}");
        assert_eq!(alpha_bounds(r + 1).1 + 1.0, from, "reference {}", r + 1);
    }
    // 255: nothing is above it; 0: everything is at or above it.
    assert!(alpha_bounds(255).0 >= 4096.0);
    assert!(alpha_bounds(0).1 < 0.0);
}

/// Vulkan first, Direct3D 12 for a card without a Vulkan driver; a named API alone; the
/// software adapter on Direct3D 12 (WARP, CI's) as before.
#[test]
fn vulkan_is_tried_first_and_a_named_api_alone() {
    use wgpu::Backends as B;
    if cfg!(windows) {
        assert_eq!(apis(None), (vec![B::VULKAN, B::DX12], false));
        assert_eq!(apis(Some("")), (vec![B::VULKAN, B::DX12], false));
        assert_eq!(apis(Some("bogus")), (vec![B::VULKAN, B::DX12], false));
        assert_eq!(apis(Some("software")), (vec![B::DX12, B::PRIMARY], true));
    }
    assert_eq!(apis(Some("vulkan")), (vec![B::VULKAN], false));
    assert_eq!(apis(Some(" Vulkan ")), (vec![B::VULKAN], false));
    assert_eq!(apis(Some("dx12")), (vec![B::DX12], false));
    assert_eq!(apis(Some("gl")), (vec![B::GL], false));
    assert_eq!(apis(Some("metal")), (vec![B::METAL], false));
}
