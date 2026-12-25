//! Tests for `window`.

use super::*;

/// The game's interval one waits for the display; `D3DPRESENT_INTERVAL_IMMEDIATE` does not,
/// `Immediate` where the surface has it.
#[test]
fn the_present_interval_picks_the_present_mode() {
    let caps = |modes: Vec<wgpu::PresentMode>| wgpu::SurfaceCapabilities {
        present_modes: modes,
        ..Default::default()
    };
    let all = caps(vec![
        wgpu::PresentMode::Fifo,
        wgpu::PresentMode::Immediate,
        wgpu::PresentMode::Mailbox,
    ]);
    if std::env::var_os("NV_D3D9_PRESENT").is_none() {
        assert_eq!(present_mode(1, &all), wgpu::PresentMode::Fifo);
        assert_eq!(present_mode(0, &all), wgpu::PresentMode::Fifo);
    }
    assert_eq!(
        present_mode(INTERVAL_IMMEDIATE, &all),
        wgpu::PresentMode::Immediate
    );
    let fifo = caps(vec![wgpu::PresentMode::Fifo]);
    assert_eq!(
        present_mode(INTERVAL_IMMEDIATE, &fifo),
        wgpu::PresentMode::AutoNoVsync
    );
}

/// A window that gives no frame rests: 100 ms, then twice as long each time in a row, up to
/// 2 s; nothing is asked during a rest; a frame shown makes the next rest short again.
#[test]
fn a_window_that_gives_no_frame_rests_longer_each_time() {
    let ms = Duration::from_millis;
    let t0 = Instant::now();
    let mut b = Backoff::new();
    assert!(!b.resting(t0));
    b.failed(t0);
    assert!(b.resting(t0 + ms(99)));
    assert!(!b.resting(t0 + ms(100)));
    let mut at = t0 + ms(100);
    for rest in [200, 400, 800, 1600, 2000, 2000] {
        b.failed(at);
        assert!(b.resting(at + ms(rest - 1)), "{rest}");
        assert!(!b.resting(at + ms(rest)), "{rest}");
        at += ms(rest);
    }
    b.shown();
    assert!(!b.resting(at));
    b.failed(at);
    assert!(b.resting(at + ms(99)));
    assert!(!b.resting(at + ms(100)), "short again after a frame");
}
