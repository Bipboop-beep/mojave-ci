//! Tests for `bright`.

use super::*;

/// A device on this machine's first API with an adapter (none: the GPU test is skipped).
fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
    crate::device::keep_drivers_for_tests();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = crate::device::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .ok()?;
    crate::device::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

/// The watch's read itself, on every system: an Rgba16Float 16 by 16 texture written by raw
/// bits (half 0.1 everywhere, +infinity at one pixel; no shader, store or resolve touches
/// them) has one pixel not finite, no dot, and a brightest finite value of about 0.1.
#[test]
fn the_read_counts_an_infinity_written_by_bits() {
    let Some((device, queue)) = device() else {
        return;
    };
    const POINT_ONE: u16 = 0x2E66;
    const INFINITY: u16 = 0x7C00;
    let mut halves = [POINT_ONE; 16 * 16 * 4];
    // Red of the pixel at (10, 10).
    halves[(10 * 16 + 10) * 4] = INFINITY;
    let bytes: Vec<u8> = halves.iter().flat_map(|h| h.to_le_bytes()).collect();
    let size = wgpu::Extent3d {
        width: 16,
        height: 16,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("HDR watch test"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(16 * 8),
            rows_per_image: Some(16),
        },
        size,
    );
    let view = texture.create_view(&Default::default());
    let target = Target {
        id: 1,
        width: 16,
        height: 16,
        format: wgpu::TextureFormat::Rgba16Float,
    };
    let mut watch = Watch::with(true);
    assert!(watch.wants(&target, texture.usage()));
    let mut encoder = device.create_command_encoder(&Default::default());
    watch.read(&device, &mut encoder, &view, target, 1, "test", None);
    queue.submit([encoder.finish()]);
    watch.map_to_ask().expect("a read-back buffer")();
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let judged = watch.collect();
    assert_eq!(judged.len(), 1, "{judged:?}");
    let (_, seen) = judged[0].1[0];
    assert_eq!((seen.not_finite, seen.dots), (1, 0), "{seen:?}");
    assert!(seen.brightest > 0.09 && seen.brightest < 0.11, "{seen:?}");
}

fn seen(not_finite: u32, dots: u32, brightest: f32) -> Seen {
    Seen {
        not_finite,
        dots,
        brightest,
    }
}

fn scene(id: u64) -> Target {
    Target {
        id,
        width: 64,
        height: 64,
        format: wgpu::TextureFormat::Rgba16Float,
    }
}

#[test]
fn a_small_targets_jump_and_non_finite_pixels_are_problems_and_a_steady_value_is_not() {
    assert_eq!(problem(&seen(0, 0, 1.0), true, Some(1.5)), None);
    assert_eq!(problem(&seen(0, 0, 1.0), true, None), None);
    assert!(problem(&seen(0, 0, 0.1), true, Some(1.0)).is_some());
    assert!(problem(&seen(0, 0, 9.0), true, Some(1.0)).is_some());
    assert!(problem(&seen(0, 0, 0.0), true, Some(1.0)).is_some());
    // A large target's value is not followed.
    assert_eq!(problem(&seen(0, 0, 100.0), false, Some(1.0)), None);
    assert!(problem(&seen(3, 0, 1.0), false, None).is_some());
    assert!(problem(&seen(0, 2, 1.0), false, None).is_some());
}

#[test]
fn the_switch_turns_the_watch_off_and_an_off_watch_never_arms() {
    assert!(on_for(None));
    assert!(on_for(Some("on")));
    assert!(!on_for(Some("off")));
    assert!(!on_for(Some("0")));
    let mut w = Watch::with(false);
    assert!(!w.armed && !w.on());
    for p in 1..=20 {
        w.next_present(p);
        assert!(!w.armed);
    }
    let mut w = Watch::with(true);
    assert!(w.armed);
    w.next_present(2);
    assert!(!w.armed);
    w.next_present(5);
    assert!(w.armed);
}

/// Bad, bad, clean, bad: one event, its start and its target lines only; it ends after
/// enough clean presents, with one line.
#[test]
fn an_event_prints_its_start_once_and_its_end_after_clean_presents_in_a_row() {
    let mut w = Watch::with(true);
    let bad = [(scene(1), "test", seen(5, 0, 1.0))];
    let clean = [(scene(1), "test", seen(0, 0, 1.0))];
    let mut lines = Vec::new();
    let mut p = 1;
    for reads in [&bad, &bad, &clean, &bad] {
        lines.extend(w.judge(p, reads));
        p += EVERY;
    }
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("went wrong"));
    for _ in 0..CLEAN_TO_END {
        lines.extend(w.judge(p, &clean));
        p += EVERY;
    }
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[2].contains("clean for"));
    assert_eq!(w.totals.events, 1);
    assert_eq!(w.totals.with_not_finite, 3);
}

/// A fault that comes and goes on every other watched present for a long stretch, then
/// events that end and begin again quickly: the lines stay bounded (one start a
/// [`START_GAP`] presents at most), and every event is counted.
#[test]
fn a_fault_that_comes_and_goes_prints_a_bounded_number_of_lines() {
    let mut w = Watch::with(true);
    let bad = [(scene(1), "test", seen(5, 1, 1.0))];
    let clean = [(scene(1), "test", seen(0, 0, 1.0))];
    let mut lines = 0;
    let mut p = 1;
    // 4000 presents of a flicker: one event that never ends.
    for i in 0..1000 {
        lines += w.judge(p, if i % 2 == 0 { &bad } else { &clean }).len();
        p += EVERY;
    }
    assert_eq!(lines, 2);
    // Events ending and beginning again (bad once, then clean long enough to end):
    // 6000 presents, so at most 6000 / START_GAP + 1 starts and as many ends.
    let mut cycles = 0;
    for _ in 0..(6000 / (EVERY * u64::from(CLEAN_TO_END + 1))) {
        lines += w.judge(p, &bad).len();
        p += EVERY;
        for _ in 0..CLEAN_TO_END {
            lines += w.judge(p, &clean).len();
            p += EVERY;
        }
        cycles += 1;
    }
    // The first cycle's bad present continues the flicker's event; each later cycle is one.
    let starts = 6000 / START_GAP as usize + 1;
    assert!(
        lines <= 2 + 1 + starts * 3,
        "{lines} lines for {cycles} cycles"
    );
    assert_eq!(w.totals.events, cycles);
    assert!(w.totals.events_unprinted >= cycles - 1 - starts as u64);
}
