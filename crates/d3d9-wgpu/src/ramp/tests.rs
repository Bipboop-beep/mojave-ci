//! Tests for `ramp`.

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

/// The test picture: 256 pixels in a row, pixel `x` with red `x`, green `255 - x`, blue
/// `(x + 85) % 256` and alpha `x` (each colour takes every level once, in a different order).
fn picture() -> Vec<[u8; 4]> {
    (0..=255u8)
        .map(|x| [x, 255 - x, x.wrapping_add(85), x])
        .collect()
}

/// [`picture`] copied through `ramp` by [`SHADER`]'s pipeline into a B8G8R8A8 frame of its
/// size on `device`, read back as red, green, blue, alpha.
fn through((device, queue): &(wgpu::Device, wgpu::Queue), ramp: &Ramp) -> Vec<[u8; 4]> {
    let size = wgpu::Extent3d {
        width: 256,
        height: 1,
        depth_or_array_layers: 1,
    };
    let format = wgpu::TextureFormat::Bgra8Unorm;
    let texture = |usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    let source = texture(wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST);
    let bgra: Vec<u8> = picture()
        .iter()
        .flat_map(|&[r, g, b, a]| [b, g, r, a])
        .collect();
    queue.write_texture(
        source.as_image_copy(),
        &bgra,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(256 * 4),
            rows_per_image: Some(1),
        },
        size,
    );
    let target = texture(wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
    let layout = layout(device);
    let pipeline = pipeline(device, &layout, format);
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());
    let rect = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM,
        mapped_at_creation: true,
    });
    if let Ok(mut m) = rect.slice(..).get_mapped_range_mut() {
        let uv: Vec<u8> = [0f32, 0.0, 1.0, 1.0]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        m.copy_from_slice(&uv);
    }
    rect.unmap();
    let ramp = buffer(device, ramp);
    let view = source.create_view(&Default::default());
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: rect.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: ramp.as_entire_binding(),
            },
        ],
    });
    let out = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 256 * 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let target_view = target.create_view(&Default::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target_view,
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
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &out,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256 * 4),
                rows_per_image: Some(1),
            },
        },
        size,
    );
    queue.submit([encoder.finish()]);
    out.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let data = out
        .slice(..)
        .get_mapped_range()
        .expect("the frame read back")
        .to_vec();
    data.chunks_exact(4)
        .map(|p| [p[2], p[1], p[0], p[3]])
        .collect()
}

/// The bytes of a ramp whose red, green and blue entries are `f(colour, i)`.
fn bytes(f: impl Fn(usize, usize) -> u16) -> Vec<u8> {
    (0..3)
        .flat_map(|c| (0..ENTRIES).map(move |i| (c, i)))
        .flat_map(|(c, i)| f(c, i).to_le_bytes())
        .collect()
}

/// `SetGammaRamp`'s bytes are red's 256 entries, then green's, then blue's, little-endian;
/// another length is not a ramp.
#[test]
fn the_ramps_bytes_are_red_then_green_then_blue() {
    let made = bytes(|c, i| (c * 1000 + i) as u16);
    let ramp = Ramp::from_bytes(&made).expect("a ramp");
    assert_eq!(ramp.to_bytes(), made, "and back");
    assert_eq!(ramp.0[0][0], 0);
    assert_eq!(ramp.0[0][255], 255);
    assert_eq!(ramp.0[1][7], 1007);
    assert_eq!(ramp.0[2][255], 2255);
    assert_eq!(Ramp::from_bytes(&[0; 0x5FE]), None);
    assert_eq!(Ramp::from_bytes(&[0; 0x602]), None);
    let words = ramp.uniform_bytes();
    assert_eq!(words.len(), 256 * 16);
    let word = |n: usize| u32::from_le_bytes(words[n * 4..n * 4 + 4].try_into().unwrap());
    // Level 7: red, green, blue, 0.
    assert_eq!([word(28), word(29), word(30), word(31)], [7, 1007, 2007, 0]);
}

/// Which ramps change nothing: Direct3D 9's own (`i * 257`) and the game's at `fGamma` 1.0
/// do; every value the brightness slider offers changes the picture (1.0 lies between two of
/// its steps); `i * 256` darkens the brightest level by one, and one changed entry is enough.
#[test]
fn the_games_ramp_at_gamma_one_changes_nothing_and_every_slider_step_does() {
    let direct3d = Ramp::from_bytes(&bytes(|_, i| (i * 257) as u16)).unwrap();
    assert!(direct3d.is_identity());
    assert_eq!(
        games_ramp(1.0),
        direct3d,
        "the game's ramp at 1.0 is Direct3D 9's"
    );
    for (step, gamma) in menu_gammas().into_iter().enumerate() {
        assert!(!games_ramp(gamma).is_identity(), "step {step}: {gamma}");
    }
    assert!(!Ramp::from_bytes(&bytes(|_, i| (i * 256) as u16))
        .unwrap()
        .is_identity());
    assert_eq!(level(255 * 256), 254);
    let mut one = direct3d.clone();
    one.0[2][100] = 101 * 257;
    assert!(!one.is_identity());
}

/// The brightness read back from a ramp is the game's `fGamma`: each slider step's own to a
/// thousandth, 1.0 for Direct3D 9's identity; none where the middle entry is 0 or full.
#[test]
fn a_ramps_brightness_is_the_games_fgamma() {
    for (step, gamma) in menu_gammas().into_iter().enumerate() {
        let back = games_ramp(gamma).gamma().expect("a curve of the game's");
        assert!(
            (back - gamma).abs() < 0.001,
            "step {step}: {back} for {gamma}"
        );
    }
    let identity = Ramp::from_bytes(&bytes(|_, i| (i * 257) as u16)).unwrap();
    let one = identity.gamma().expect("a curve");
    assert!((one - 1.0).abs() < 0.001, "{one}");
    for middle in [0, u16::MAX] {
        let mut flat = identity.clone();
        flat.0[0][128] = middle;
        assert_eq!(flat.gamma(), None, "{middle}");
    }
}

/// The brightness lines are bounded. 100 ramps of different values one frame apart (60 a
/// second, as `SetGamma` sent by a mod every frame), then two seconds of presents: three lines,
/// the first value at once, one a second later while they keep changing, and the value they
/// settled at a second after the last. 100 ramps of one value, or of values the same to two
/// places: one line. A value back at the last one printed before its line was due: nothing more.
#[test]
fn a_ramp_every_frame_prints_a_line_a_second_at_most() {
    let frame = Duration::from_micros(16_667);
    let run = |gammas: &[f32]| {
        let mut said = Said::default();
        let mut printed = Vec::new();
        let mut t = Instant::now();
        for &gamma in gammas {
            printed.extend(said.ramp(change_line(&games_ramp(gamma)), t));
            printed.extend(said.present(t));
            t += frame;
        }
        for _ in 0..120 {
            printed.extend(said.present(t));
            t += frame;
        }
        printed
    };
    let changing: Vec<f32> = (0..100).map(|n| 0.6 + n as f32 * 0.008).collect();
    let printed = run(&changing);
    assert_eq!(printed.len(), 3, "{printed:?}");
    assert_eq!(printed[0], "brightness 0.60 applied in the window");
    assert_eq!(printed[2], change_line(&games_ramp(changing[99])));
    assert_eq!(run(&[1.4; 100]).len(), 1);
    let close: Vec<f32> = (0..100).map(|n| 1.401 + n as f32 * 0.00003).collect();
    assert_eq!(run(&close), vec!["brightness 1.40 applied in the window"]);
    // Back at the printed value before the next line was due: the held one is dropped.
    let mut said = Said::default();
    let t = Instant::now();
    let a = change_line(&games_ramp(1.4));
    assert_eq!(said.ramp(a.clone(), t), Some(a.clone()));
    assert_eq!(said.ramp(change_line(&games_ramp(0.6)), t + frame), None);
    assert_eq!(said.ramp(a, t + frame * 2), None);
    assert_eq!(said.present(t + Duration::from_secs(5)), None);
}

/// The brightness in plain words: a ramp's log line (a step's value to two places, the
/// identity as off, a ramp not of the game's curve as such), and the F12 report's place line
/// from what the window shows, each one line.
#[test]
fn the_brightness_is_said_in_plain_words() {
    let g = menu_gammas();
    assert_eq!(
        change_line(&games_ramp(g[15])),
        "brightness 0.60 applied in the window"
    );
    assert_eq!(
        change_line(&games_ramp(g[0])),
        "brightness 1.40 applied in the window"
    );
    let identity = Ramp::from_bytes(&bytes(|_, i| (i * 257) as u16)).unwrap();
    assert_eq!(
        change_line(&identity),
        "brightness 1.00 (the default): off, the window shows the picture as drawn"
    );
    let mut own = identity.clone();
    own.0[0][128] = u16::MAX;
    assert_eq!(
        change_line(&own),
        "brightness applied in the window (a ramp not of the game's curve)"
    );
    // What the window shows, for the report (the only test that sets it).
    set_shown(None);
    assert_eq!(shown(), None);
    assert_eq!(
        place_line(),
        "brightness in the window: none (the picture as drawn)\n"
    );
    set_shown(Some(&games_ramp(g[15])));
    assert!(shown().is_some_and(|s| (s - 0.6).abs() < 0.001));
    assert_eq!(
        place_line(),
        "brightness in the window: 0.60 (fGamma; picture.bmp is without it)\n"
    );
    set_shown(Some(&own));
    assert!(shown().is_some_and(f32::is_nan));
    assert_eq!(
        place_line(),
        "brightness in the window: a ramp not of the game's curve (picture.bmp is without it)\n"
    );
    set_shown(None);
    for line in [FIRST_LINE.to_string(), change_line(&own), place_line()] {
        assert_eq!(line.trim_end().lines().count(), 1, "{line}");
    }
}

/// The slider's ends and middle as `007d19c0` makes them from its default ends: the darkest
/// step 1.4, the brightest 0.6, every step brighter than the one before.
#[test]
fn the_sliders_steps_run_from_the_darkest_to_the_brightest() {
    let g = menu_gammas();
    assert_eq!(g[0], 1.4);
    assert_eq!(g[15], 0.6);
    assert!(g.windows(2).all(|w| w[1] < w[0]), "{g:?}");
    // The middle of mid grey: darker at the first step, brighter at the last.
    assert!(level(games_ramp(g[0]).0[0][128]) < 128);
    assert!(level(games_ramp(g[15]).0[0][128]) > 128);
}

/// The pass on the GPU, on every system with an adapter: Direct3D 9's identity ramp gives
/// every pixel back unchanged (alpha too); a ramp with a different curve per colour (red
/// inverted, green a step at 128, blue a fixed level) maps each colour by its own; and the
/// ramp the game sets for each of the slider's 16 steps maps every level to its entry's
/// [`level`] exactly (level 12 at the darkest step: entry 908, 3.53 levels, shown as 4).
#[test]
fn the_pass_maps_every_level_through_its_colours_entry() {
    let Some(gpu) = device() else {
        eprintln!("no GPU adapter: the brightness pass test is skipped");
        return;
    };
    let identity = Ramp::from_bytes(&bytes(|_, i| (i * 257) as u16)).unwrap();
    assert_eq!(
        through(&gpu, &identity),
        picture(),
        "Direct3D 9's identity ramp: the picture unchanged"
    );
    let curves = Ramp::from_bytes(&bytes(|c, i| match c {
        0 => (65535 - i * 257) as u16,
        1 if i < 128 => 0,
        1 => 65535,
        _ => 100 * 257,
    }))
    .unwrap();
    let out = through(&gpu, &curves);
    for (x, (seen, [r, g, _, a])) in out.iter().zip(picture()).enumerate() {
        let step = if g < 128 { 0 } else { 255 };
        assert_eq!(*seen, [255 - r, step, 100, a], "pixel {x}");
    }
    for (step, gamma) in menu_gammas().into_iter().enumerate() {
        let ramp = games_ramp(gamma);
        let out = through(&gpu, &ramp);
        for (x, (seen, want)) in out.iter().zip(picture()).enumerate() {
            for c in 0..3 {
                let entry = ramp.0[c][usize::from(want[c])];
                assert_eq!(
                    seen[c],
                    level(entry),
                    "step {step} ({gamma}), pixel {x}, colour {c}: level {} entry {entry}",
                    want[c]
                );
            }
            assert_eq!(seen[3], want[3], "step {step}, pixel {x}: alpha kept");
        }
    }
}
