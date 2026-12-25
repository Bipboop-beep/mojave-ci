//! Tests for `loading`.

#[test]
fn the_icon_holds_the_256_pixel_logo_and_the_128_one() {
    let logos = super::logos();
    let sizes: Vec<(u32, u32, usize)> = logos.iter().map(|(w, h, p)| (*w, *h, p.len())).collect();
    assert_eq!(
        sizes,
        [(256, 256, 256 * 256 * 4), (128, 128, 128 * 128 * 4)]
    );
    for (_, _, px) in &logos {
        // Not all transparent: the picture is there.
        assert!(px.chunks_exact(4).filter(|p| p[3] > 0).count() > 1000);
    }
}

/// Off Windows the overlay text comes from the port's bitmap font (it used to be none: the
/// F11 counter showed no numbers there).
#[cfg(not(windows))]
#[test]
fn off_windows_the_bitmap_font_draws_the_overlay_text() {
    let got = super::text_image("Preparing shaders 212 of 1,480", 24, super::STATUS_FONT);
    assert_eq!(
        got,
        Some(crate::bitmap_font::raster(
            "Preparing shaders 212 of 1,480",
            3
        ))
    );
    let (w, h, _) = got.expect("drawn");
    assert_eq!((w, h), (30 * 18, 24));
    let (_, two, _) = super::text_image("one\ntwo", 12, super::LOG_FONT).expect("drawn");
    let (_, one, _) = super::text_image("one", 12, super::LOG_FONT).expect("drawn");
    assert_eq!(two, 2 * one);
}

#[cfg(windows)]
#[test]
fn gdi_draws_the_status_line_and_the_log() {
    let (w, h, px) =
        super::text_image("Preparing shaders 212 of 1,480", 24, super::STATUS_FONT).expect("GDI");
    assert!(w > 100 && h >= 20, "{w}x{h}");
    assert!(px.chunks_exact(4).any(|p| p[3] == 255));
    let (_, two, _) = super::text_image("one\ntwo", 12, super::LOG_FONT).expect("GDI");
    let (_, one, _) = super::text_image("one", 12, super::LOG_FONT).expect("GDI");
    assert_eq!(two, 2 * one);
}

/// A run that ends while its output is captured loses none of it: the child (this test run
/// again) captures, prints 2,000 lines of 100 bytes on each stream in turn (more than a pipe holds, so a
/// pipe is full when it ends) and ends as
/// `engine_platform::end_process` does; each line reaches its own stream exactly once.
#[cfg(windows)]
#[test]
fn a_run_ending_while_captured_loses_no_line() {
    if std::env::var_os("NV_CAPTURE_CHILD").is_some() {
        let _capture = super::capture_output();
        // The test harness's "test ... " has no line end yet.
        println!();
        let pad = "x".repeat(90);
        for i in 0..2000 {
            println!("out {i} {pad}");
            eprintln!("err {i} {pad}");
        }
        // Last a line of 200,000 bytes on each: most of it still in the pipe at the end.
        println!("{}", "y".repeat(200_000));
        eprintln!("{}", "z".repeat(200_000));
        super::finish_output();
        std::process::exit(0);
    }
    let me = std::env::current_exe().expect("the test binary");
    let out = std::process::Command::new(me)
        .args([
            "loading::tests::a_run_ending_while_captured_loses_no_line",
            "--exact",
            "--nocapture",
            "--test-threads",
            "1",
        ])
        .env("NV_CAPTURE_CHILD", "1")
        .output()
        .expect("the child");
    let (o, e) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    let (y, z) = ("y".repeat(200_000), "z".repeat(200_000));
    assert_eq!(
        o.lines().filter(|l| *l == y).count(),
        1,
        "the last line out"
    );
    assert_eq!(
        e.lines().filter(|l| *l == z).count(),
        1,
        "the last line err"
    );
    let pad = "x".repeat(90);
    for i in 0..2000 {
        let (want_o, want_e) = (format!("out {i} {pad}"), format!("err {i} {pad}"));
        assert_eq!(o.lines().filter(|l| *l == want_o).count(), 1, "{want_o}");
        assert_eq!(e.lines().filter(|l| *l == want_e).count(), 1, "{want_e}");
    }
}
