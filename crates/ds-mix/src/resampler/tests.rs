//! Tests for `resampler`.

use super::*;

/// Which tables a test of the converter runs on: Windows' the player's DLL's, elsewhere the
/// formula's ([`Tables::generated`]).
fn tables_source() -> &'static str {
    if cfg!(windows) {
        "RESAMPLEDMO.DLL's tables"
    } else {
        "the tables made from their formula (Tables::generated)"
    }
}

/// The formula's tables bit for bit on every system (a hash of their bits, taken on Windows,
/// where the same tables are compared with the DLL's in `tests_generated`): another system's
/// `sin` or `sqrt` giving another `f32` anywhere fails here.
#[test]
fn the_formulas_tables_are_the_same_on_every_system() {
    let t = Tables::generated();
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for table in [
        &t.sinc_offset,
        &t.sinc_slope,
        &t.window_offset,
        &t.window_slope,
    ] {
        for v in table.iter() {
            for b in v.to_bits().to_le_bytes() {
                hash = (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
    }
    eprintln!("generated tables hash {hash:#018x}");
    assert_eq!(hash, GENERATED_HASH);
}

/// [`the_formulas_tables_are_the_same_on_every_system`]'s hash.
const GENERATED_HASH: u64 = 0xbc3f_3f0f_85ca_efe2;

/// The test signal of `scripts/dsmix-measure` (16-bit, mono).
fn signal(frames: usize) -> Vec<f32> {
    let mut x = 0x1234_5678u32;
    (0..frames)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            ((x % 2001) as i32 - 1000) as f32 / 32768.0
        })
        .collect()
}

fn run(mut c: Converter, x: &[f32], periods: usize) -> Vec<f32> {
    let mut out = vec![Vec::new()];
    for _ in 0..periods {
        c.period(
            480,
            &mut |k, f| f[0] = x.get(k as usize).copied().unwrap_or(0.0),
            &mut out,
        );
    }
    out.remove(0)
}

/// What `dsound.dll` handed the audio engine (`DSMIX_HOOK`, 2026-10-28) for the test signal:
/// output frames 0..8 and 20000..20004, `f32` bits.
const APL_44100: [(usize, u32); 6] = [
    (0, 0),
    (1, 0xba35_cf0b),
    (2, 0x3cce_4849),
    (3, 0x3cc7_92f4),
    (20000, 0xbc0b_a97f),
    (20001, 0xbaba_986d),
];
/// The same for the first converter, 22100 frames at 44100 Hz (`src_end_22100`), up to its
/// last sound (24087).
const DMO_44100: [(usize, u32); 7] = [
    (0, 0x3ce9_dd04),
    (1, 0x3cb7_2578),
    (2, 0xbc0d_bbed),
    (3, 0xbc82_d357),
    (20000, 0xbc07_77c1),
    (20001, 0xb8f9_0a20),
    (24087, 0xb283_e296),
];

/// [`AplFrames`] takes what [`Apl`] takes, period by period: both kernels, rates up, down and
/// the device's own, retuned while it runs.
#[test]
fn the_frame_counter_takes_what_the_converter_takes() {
    let x = signal(4000);
    for lanes in [true, false] {
        for (frequency, retuned) in [
            (22050, 16537),
            (11025, 11040),
            (22071, 22050),
            (48000, 44100),
            (44100, 60000),
            (16537, 8000),
        ] {
            let mut apl = Apl::new(frequency, 48000, 1, lanes);
            let mut counter = AplFrames::new(frequency, 48000, lanes);
            let mut out = vec![Vec::new()];
            for period in 0..60 {
                if period == 25 {
                    apl.retune(retuned, 48000);
                    counter.retune(retuned, 48000);
                }
                let before = apl.fed();
                apl.period(
                    480,
                    &mut |k, f| f[0] = x.get(k as usize).copied().unwrap_or(0.0),
                    &mut out,
                );
                assert_eq!(
                    counter.period(),
                    apl.fed() - before,
                    "{frequency} then {retuned}, lanes {lanes}, period {period}"
                );
            }
        }
    }
}

#[test]
fn the_constants_are_the_dlls() {
    let bits = [LA, LB, LC, LD, LA_INVERSE, SIXTH, THIRD].map(f32::to_bits);
    assert_eq!(
        bits,
        [
            0xbf0c_e1da,
            0x3f4b_2ff5,
            0xbf4b_2ff5,
            0x3f0c_e1da,
            0xbfe8_9768,
            0x3e2a_aaab,
            0x3eaa_aaab
        ]
    );
    assert_eq!(1.073_741_8e9_f32, (1u32 << 30) as f32);
}

/// A 32-bit PE made here: one section with the tables and the block at `block`.
fn pe_with_tables(block: usize) -> Vec<u8> {
    const BASE: u32 = 0x1000_0000;
    const RVA: u32 = 0x1000;
    const RAW: usize = 0x200;
    let mut file = vec![0u8; RAW];
    file[0x3c] = 0x40;
    file[0x40..0x44].copy_from_slice(b"PE\0\0");
    file[0x44..0x46].copy_from_slice(&0x14cu16.to_le_bytes());
    file[0x46..0x48].copy_from_slice(&1u16.to_le_bytes());
    file[0x54..0x56].copy_from_slice(&0xe0u16.to_le_bytes());
    file[0x58 + 28..0x58 + 32].copy_from_slice(&BASE.to_le_bytes());
    let size = 2 * (16384 + 1024) * 4 + 0x1000;
    let section = 0x58 + 0xe0;
    file[section + 8..section + 12].copy_from_slice(&(size as u32).to_le_bytes());
    file[section + 12..section + 16].copy_from_slice(&RVA.to_le_bytes());
    file[section + 16..section + 20].copy_from_slice(&(size as u32).to_le_bytes());
    file[section + 20..section + 24].copy_from_slice(&(RAW as u32).to_le_bytes());
    file.resize(RAW + size, 0);
    let va = |at: usize| BASE + RVA + at as u32;
    let (sinc, slope, window, window_slope) = (
        0x1000usize,
        0x1000 + 16384 * 4,
        0x1000 + 2 * 16384 * 4,
        0x1000 + 2 * 16384 * 4 + 1024 * 4,
    );
    for (at, count, value) in [
        (sinc, 16384, 1.0f32),
        (slope, 16384, 0.5),
        (window, 1024, 1.0),
        (window_slope, 1024, 0.25),
    ] {
        for i in 0..count {
            file[RAW + at + 4 * i..RAW + at + 4 * i + 4].copy_from_slice(&value.to_le_bytes());
        }
    }
    let mut put = |o: usize, w: u32| {
        file[RAW + block + o..RAW + block + o + 4].copy_from_slice(&w.to_le_bytes());
    };
    put(0, va(sinc));
    put(4, va(slope));
    put(0xc, 0x3fff_0000);
    put(0x10, 16);
    put(0x14, 0xffff);
    put(0x1c, va(window));
    put(0x20, va(window_slope));
    put(0x28, 0x3ff0_0000);
    put(0x2c, 20);
    put(0x30, 0xf_ffff);
    file
}

#[test]
fn the_tables_are_found_wherever_a_build_puts_them() {
    for block in [0x40, 0x804] {
        let t = Tables::read(&pe_with_tables(block)).expect("the block");
        assert_eq!((t.sinc_offset[9], t.sinc_slope[9]), (1.0, 0.5));
        assert_eq!((t.window_offset[9], t.window_slope[9]), (1.0, 0.25));
    }
    // No block, or one whose tables aren't the curves.
    let mut file = pe_with_tables(0x40);
    file[0x200 + 0x40 + 0xc + 2] = 0;
    assert!(Tables::read(&file).is_none());
    let mut file = pe_with_tables(0x40);
    file[0x200 + 0x1000..0x200 + 0x1004].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(Tables::read(&file).is_none());
}

#[test]
fn the_first_converter_designs_as_the_dll_does() {
    let Some(t) = tables() else {
        eprintln!("SKIPPED: no RESAMPLEDMO.DLL on this machine");
        return;
    };
    eprintln!("RAN against {}", tables_source());
    let d = design(t, 44100.0, 48000.0, 0.0, true, &mut None);
    assert_eq!(
        (d.l, d.m, d.fc, d.taps, 2 * d.span + 500),
        (160, 147, 32, 68, 638)
    );
    assert!(d.table.is_some());
    let d = design(t, 60000.0, 48000.0, 0.0, true, &mut None);
    assert_eq!(
        (d.l, d.m, d.fc, d.taps, 2 * d.span + 500),
        (4, 5, 39, 80, 668)
    );
    // 22071 on 48000 needs 16000 phases: the DLL's curve path.
    let d = design(t, 22071.0, 48000.0, 0.0, true, &mut None);
    assert!(d.table.is_none() && (d.l, d.m) == (16000, 7357));
}

#[test]
fn the_first_converter_asks_for_what_the_dll_asks_for() {
    let Some(mut c) = Dmo::new(44100, 48000, 1).filter(|_| tables().is_some()) else {
        eprintln!("SKIPPED: no RESAMPLEDMO.DLL on this machine");
        return;
    };
    eprintln!("RAN against {}", tables_source());
    let x = signal(4000);
    let mut out = vec![Vec::new()];
    let mut fed = Vec::new();
    for _ in 0..3 {
        c.period(480, &mut |k, f| f[0] = x[k as usize], &mut out);
        fed.push(c.fed());
    }
    // `GetRequiredInputFrames(480)` from the DLL: 474, 441, 441.
    assert_eq!(fed, [474, 915, 1356]);
}

#[test]
fn the_first_converter_gives_the_measured_samples() {
    let Some(c) = Dmo::new(44100, 48000, 1) else {
        eprintln!("SKIPPED: no RESAMPLEDMO.DLL on this machine");
        return;
    };
    eprintln!("RAN against {}", tables_source());
    let x = signal(22100);
    let out = run(Converter::Dmo(Box::new(c)), &x, 51);
    for (at, bits) in DMO_44100 {
        assert_eq!(out[at].to_bits(), bits, "frame {at}");
    }
}

#[test]
fn the_second_converter_gives_the_measured_samples() {
    let x = signal(22050);
    let out = run(Converter::Apl(Apl::new(44100, 48000, 1, true)), &x, 42);
    for (at, bits) in APL_44100 {
        assert_eq!(out[at].to_bits(), bits, "frame {at}");
    }
}
