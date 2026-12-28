use super::Gpu;

/// The backend's own loading screen, a sepia test card: the logo in its first ring; the bar
/// filled to the fraction done (a quarter against three quarters: some row has the ink fill at
/// three quarters where it has the paper inside the bar at a quarter); and (on Windows,
/// where GDI draws the text) another status line changes pixels. A window narrower than the bar
/// still draws.
#[test]
fn the_loading_screen_shows_the_logo_the_text_and_the_bar() {
    let Some(mut g) = Gpu::new(4, 1) else { return };
    let p = |status: &str, done: f32| d3d9_wgpu::loading::Progress {
        title: "Loading".into(),
        status: status.into(),
        done: Some(done),
    };
    let (w, h) = (640u32, 360u32);
    let d = g.b.inner.device().expect("the device");
    let quarter = d.progress_pixels(w, h, &p("Preparing shaders 212 of 1480", 0.25));
    let most = d.progress_pixels(w, h, &p("Preparing shaders 212 of 1480", 0.75));
    let other = d.progress_pixels(w, h, &p("Preparing shaders 1111 of 1480", 0.25));
    // Narrower than the bar (64 pixels at least) and the logo: no underflow, a picture.
    let narrow = d.progress_pixels(40, 30, &p("x", 0.5));
    assert_eq!(narrow.len(), 40 * 30 * 4);
    assert_eq!(quarter.len(), (w * h * 4) as usize);
    let at = |px: &[u8], x: u32, y: u32| {
        let i = ((y * w + x) * 4) as usize;
        [px[i], px[i + 1], px[i + 2]]
    };
    // The card: sepia paper (red well above blue) over most of it.
    let sepia = quarter
        .chunks_exact(4)
        .filter(|p| p[2] > 80 && p[2] > p[0].saturating_add(30))
        .count();
    assert!(sepia > (w * h / 2) as usize, "{sepia} sepia pixels");
    // The logo in the first ring (the card has no ink there): dark pixels near the centre.
    let (cx, cy, r) = (w / 2, h * 44 / 100, h / 2 * 30 / 100);
    let dark = (cy - r..cy + r)
        .flat_map(|y| (cx - r..cx + r).map(move |x| (x, y)))
        .filter(|&(x, y)| x.abs_diff(cx).pow(2) + y.abs_diff(cy).pow(2) < r * r)
        .filter(|&(x, y)| at(&quarter, x, y).iter().all(|&c| c < 90))
        .count();
    assert!(dark > 200, "{dark} dark pixels of the logo");
    // The bar, centred under the banner: in its middle column the ink fill (dark) at three
    // quarters where a quarter shows the paper inside it, in the same row.
    let x = w / 2;
    let fill = |c: [u8; 3]| c.iter().all(|&v| v < 90);
    let paper = |c: [u8; 3]| c[2] > 150;
    let row = (0..h)
        .find(|&y| fill(at(&most, x, y)) && paper(at(&quarter, x, y)))
        .expect("no row with the bar filled at 3/4 and empty at 1/4");
    let empty = p("Preparing shaders 212 of 1480", 0.0);
    let full = p("Preparing shaders 212 of 1480", 1.0);
    assert!(paper(at(&d.progress_pixels(w, h, &empty), x, row)));
    assert!(fill(at(&d.progress_pixels(w, h, &full), x, row)));
    assert_eq!(d.progress_pixels(40, 30, &empty).len(), 4_800);
    assert_eq!(d.progress_pixels(40, 30, &full).len(), 4_800);
    #[cfg(windows)]
    {
        let changed = quarter
            .chunks_exact(4)
            .zip(other.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count();
        assert!(
            changed > 20,
            "{changed} pixels changed with the status line"
        );
    }
    #[cfg(not(windows))]
    let _ = other;
    // NV_LOADING_PICTURE=<file.bmp>: the card at 1920 by 1080 with some of a run's lines, to
    // look at.
    if let Some(file) = std::env::var_os("NV_LOADING_PICTURE") {
        d3d9_wgpu::loading::show_lines(&[
            "NV_D3D9 wgpu: pipeline cache wgpu_pipeline_cache_vulkan.bin: 18908 KB read",
            "NV_D3D9 wgpu: pipeline list: 272 entries (272 shipped, 0 more; 0 lines not read)",
            "NV_D3D9 wgpu: the game's device on the adapter (Vulkan) (1920x1080, format 22)",
            "NV_D3D9 wgpu: Loading: Preparing shaders 263 of 1038 (25%)",
            "NV_D3D9 wgpu: Loading: Preparing shaders 508 of 1038 (49%)",
        ]);
        let (w, h) = (1920u32, 1080u32);
        let px = d.progress_pixels(w, h, &p("Preparing shaders 508 of 1038", 0.49));
        d3d9_wgpu::loading::show_lines(&[]);
        let mut bmp = b"BM".to_vec();
        for v in [
            54 + w * h * 4,
            0,
            54,
            40,
            w,
            (h as i32).wrapping_neg() as u32,
        ] {
            bmp.extend_from_slice(&v.to_le_bytes());
        }
        bmp.extend_from_slice(&[1, 0, 32, 0]);
        bmp.extend_from_slice(&[0; 24]);
        bmp.extend_from_slice(&px);
        std::fs::write(file, bmp).expect("the picture");
    }
}

/// The frame-rate counter over a game's frame: readable on a dark frame (light glyphs) and on a
/// bright one (its dark plate), only in the top-right corner, every other pixel the frame's own
/// (it is drawn over the frame already there, not instead of it). Windows only: GDI draws its
/// glyphs. `NV_FPS_PICTURE=<file.bmp>`: the counter at 1920 by 1080 over a mid-grey frame, to
/// look at.
#[cfg(windows)]
#[test]
fn the_frame_rate_counter_sits_over_the_frame_in_its_top_right_corner() {
    let Some(mut g) = Gpu::new(4, 1) else { return };
    let (w, h) = (640u32, 360u32);
    let readout = d3d9_wgpu::frame_rate::Readout {
        fps: 144,
        slowest_tenths_ms: 93,
    };
    let d = g.b.inner.device().expect("the device");
    let dark = d.frame_rate_pixels(w, h, [0.1, 0.1, 0.1, 1.0], readout);
    let bright = d.frame_rate_pixels(w, h, [1.0, 1.0, 1.0, 1.0], readout);
    assert_eq!(dark.len(), (w * h * 4) as usize);
    let at = |px: &[u8], x: u32, y: u32| {
        let i = ((y * w + x) * 4) as usize;
        [px[i], px[i + 1], px[i + 2]]
    };
    let corner = |x: u32, y: u32| x >= w - 160 && y < 60;
    let (bg_dark, bg_bright) = (at(&dark, 0, h - 1), at(&bright, 0, h - 1));
    assert!(bg_dark.iter().all(|&c| c < 40), "{bg_dark:?}");
    assert_eq!(bg_bright, [255, 255, 255]);
    let mut light_in_dark = 0;
    let mut dark_in_bright = 0;
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (at(&dark, x, y), at(&bright, x, y));
            if !corner(x, y) {
                assert_eq!(
                    (a, b),
                    (bg_dark, bg_bright),
                    "outside the corner at {x},{y}"
                );
                continue;
            }
            light_in_dark += usize::from(a.iter().all(|&c| c > 200));
            dark_in_bright += usize::from(b.iter().all(|&c| c < 140));
        }
    }
    assert!(
        light_in_dark > 40,
        "{light_in_dark} light glyph pixels on the dark frame"
    );
    assert!(
        dark_in_bright > 1000,
        "{dark_in_bright} plate pixels on the bright frame"
    );
    // Another readout changes the glyphs.
    let other = d.frame_rate_pixels(
        w,
        h,
        [0.1, 0.1, 0.1, 1.0],
        d3d9_wgpu::frame_rate::Readout {
            fps: 37,
            slowest_tenths_ms: 412,
        },
    );
    assert!(dark
        .chunks_exact(4)
        .zip(other.chunks_exact(4))
        .any(|(a, b)| a != b));
    if let Some(file) = std::env::var_os("NV_FPS_PICTURE") {
        let (w, h) = (1920u32, 1080u32);
        let px = d.frame_rate_pixels(w, h, [0.45, 0.5, 0.55, 1.0], readout);
        std::fs::write(file, d3d9_wgpu::shot::bmp(w, h, &px)).expect("the picture");
    }
}
