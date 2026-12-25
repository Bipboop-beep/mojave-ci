//! Tests for `dsfx`.

use super::*;

/// A made-up correction table (not the DLL's): the tests check the arithmetic only.
const TABLE: [f64; 32] = [1.25; 32];

/// The distortion's coefficients bit for bit, on every system: the game's parameters
/// `[-18.2, 0, 5000, 1135, 5000]` at the rates its sounds use, and two other gains, with the
/// DLL's edge table. The bits were taken on Windows (2026-11-17), where the capture replay
/// matches DirectSound. Off Windows the result rests on that system's `cos`, `tan` and `pow`;
/// a maths library that rounds one of them differently fails here instead of changing the
/// sound silently. (rate, gain, shift, then the bits of gain, feedback, input, centre, width.)
#[test]
fn the_coefficients_are_pinned_bit_for_bit() {
    const PINNED: [(u32, f32, u32, u32, u32, u32, u32, u32); 9] = [
        (
            11025, -18.2, 2, 0x3e0dec66, 0x3f21e89b, 0x3f464bf8, 0x3f000000, 0x3efeeead,
        ),
        (
            22050, -18.2, 2, 0x3e01d7a8, 0x3f4fb15b, 0x3f15aa51, 0xbe1502fd, 0x3f383098,
        ),
        (
            32000, -18.2, 2, 0x3dbd1337, 0x3f6821f2, 0x3ed7dfe4, 0xbf0e39da, 0x3f4c79f8,
        ),
        (
            44100, -18.2, 2, 0x3d821989, 0x3f733ae9, 0x3e9fb046, 0xbf41be39, 0x3f599f23,
        ),
        (
            48000, -18.2, 2, 0x3d69abdb, 0x3f753107, 0x3e9333c3, 0xbf4b1934, 0x3f5c88fa,
        ),
        (
            22050, 0.0, 2, 0x3f83ecc3, 0x3f4fb15b, 0x3f15aa51, 0xbe1502fd, 0x3f383098,
        ),
        (
            48000, 0.0, 2, 0x3eed6b42, 0x3f753107, 0x3e9333c3, 0xbf4b1934, 0x3f5c88fa,
        ),
        (
            22050, -40.0, 2, 0x3c28dd22, 0x3f4fb15b, 0x3f15aa51, 0xbe1502fd, 0x3f383098,
        ),
        (
            48000, -40.0, 2, 0x3b97f2b9, 0x3f753107, 0x3e9333c3, 0xbf4b1934, 0x3f5c88fa,
        ),
    ];
    let mut differ = Vec::new();
    for (rate, g, shift, gain, feedback, input, centre, width) in PINNED {
        let c = Coefficients::new(rate, [g, 0.0, 5000.0, 1135.0, 5000.0], &EDGE_TABLE);
        let got = [
            ("gain", c.gain.to_bits(), gain),
            ("feedback", c.feedback.to_bits(), feedback),
            ("input", c.input.to_bits(), input),
            ("centre", c.centre.to_bits(), centre),
            ("width", c.width.to_bits(), width),
        ];
        if c.shift != shift {
            differ.push(format!(
                "{rate} Hz, gain {g}: shift {} (pinned {shift})",
                c.shift
            ));
        }
        for (field, bits, pinned) in got {
            if bits != pinned {
                differ.push(format!(
                    "{rate} Hz, gain {g}: {field} {bits:#010x} (pinned {pinned:#010x})"
                ));
            }
        }
    }
    assert!(differ.is_empty(), "{}", differ.join("; "));
}

/// The constants are the DLL's: a fresh measurement of the `dsdmo.dll` this Windows has
/// gives them, entry for entry (a different DLL version would show here, and in the run's
/// log through [`differs`]).
#[cfg(windows)]
#[test]
fn the_constants_are_the_measured_table() {
    let measured = measure_edge_table()
        .expect("the distortion's edge table could not be measured from dsdmo.dll");
    assert_eq!(differs(&measured), None);
    assert_eq!(measured, EDGE_TABLE);
    assert_eq!(edge_table(), Some(&EDGE_TABLE));
}

/// Off Windows (no `dsdmo.dll`) the table is the constants.
#[cfg(not(windows))]
#[test]
fn off_windows_the_table_is_the_constants() {
    assert_eq!(edge_table(), Some(&EDGE_TABLE));
}

/// A table that differs is named entry by entry; the constants themselves are not.
#[test]
fn a_different_table_is_named() {
    assert_eq!(differs(&EDGE_TABLE), None);
    let mut other = EDGE_TABLE;
    other[6] = 1.18;
    let why = differs(&other).expect("named");
    assert!(why.contains("6: 1.18 (the constant 1.17)"), "{why}");
    assert!(!why.contains("7:"), "{why}");
    // The values have the DLL's shape: 1 at the end of each exponent group (3, 7, 15, 31),
    // two decimals, between 1 and 2.
    for i in [0, 1, 3, 7, 15, 31] {
        assert_eq!(EDGE_TABLE[i], 1.0, "{i}");
    }
    for v in EDGE_TABLE {
        assert!(
            (1.0..2.0).contains(&v) && ((v * 100.0).round() / 100.0) == v,
            "{v}"
        );
    }
}

#[test]
fn the_waveshaper_packs_the_value() {
    // 3 with shift 2: two doublings (12) use the shift up, exponent 0: 12 >> 2.
    assert_eq!(shape(3.0, 2), 3.0);
    // A negative value is the complement, sign kept: !3 = -4.
    assert_eq!(shape(-3.0, 2), -4.0);
    // 2^30 reaches the top bit after one doubling: exponent (1 left + 1) << 29, rest 0.
    assert_eq!(shape(1_073_741_824.0, 2), (2u32 << 29) as f32);
    // Out of range reads as the integer indefinite value (sign set, magnitude 2^31).
    assert_eq!(shape(5e9, 2), shape(-5e9, 2));
    assert_eq!(shape(0.0, 7), 0.0);
}

#[test]
fn the_coefficients_follow_the_parameters() {
    let c = Coefficients::new(48000, [-18.2, 0.0, 5000.0, 1135.0, 5000.0], &TABLE);
    assert_eq!(c.shift, 2);
    assert!(c.feedback > 0.0 && c.feedback < 1.0);
    assert!((c.input * c.input + c.feedback * c.feedback - 1.0).abs() < 1e-6);
    // Frequencies above a third of the rate are held there: at 11025 Hz the 5000 Hz cutoff
    // and centre are 3675 Hz.
    let low = Coefficients::new(11025, [-18.2, 0.0, 5000.0, 1135.0, 5000.0], &TABLE);
    let held = Coefficients::new(11025, [-18.2, 0.0, 3675.0, 1135.0, 3675.0], &TABLE);
    assert_eq!(low, held);
}

#[test]
fn mono_rounds_and_stereo_truncates() {
    let c = Coefficients::new(48000, [0.0, 0.0, 5000.0, 1135.0, 5000.0], &TABLE);
    let mut mono = Distortion::new(c);
    let mut stereo = Distortion::new(c);
    for x in [1000i16, -2000, 3000, 0, 7] {
        let mut m = x.to_le_bytes();
        let mut s = [x.to_le_bytes(), x.to_le_bytes()].concat();
        let y = {
            let mut d = mono.clone();
            d.step(0, f32::from(x))
        };
        mono.frame(&mut m, 1, 16);
        stereo.frame(&mut s, 2, 16);
        assert_eq!(i16::from_le_bytes(m), ties_even(y) as i16);
        assert_eq!(i16::from_le_bytes([s[0], s[1]]), y as i16);
        assert_eq!(s[0..2], s[2..4]);
    }
}

#[test]
fn the_chain_starts_32_frames_early_and_keeps_ahead() {
    let c = Coefficients::new(48000, [0.0, 0.0, 5000.0, 1135.0, 5000.0], &TABLE);
    let source: Vec<u8> = (0..1000i32)
        .flat_map(|i| (((i * 37) % 2001 - 1000) as i16).to_le_bytes())
        .collect();
    let mut chain = Chain::new(source.clone(), Distortion::new(c), 1, 16);
    let mut out = vec![0u8; source.len()];
    chain.start(&mut out, 0);
    chain.keep_ahead(&mut out, 0, 100, true);
    // By hand: the last 32 frames, then the first 100.
    let mut d = Distortion::new(c);
    let mut expect = source.clone();
    for f in (968..1000).chain(0..100) {
        d.frame(&mut expect[2 * f..2 * f + 2], 1, 16);
    }
    assert_eq!(out[..200], expect[..200]);
    // Asking again for less does nothing more.
    chain.keep_ahead(&mut out, 50, 10, true);
    assert_eq!(out[..200], expect[..200]);
}
