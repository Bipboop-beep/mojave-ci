//! Tests for `num`.

use super::*;

/// The constants are the DLL's (its doubles at 0x407c10, 0x407c00, 0x4014f8, 0x407e58,
/// 0x407ee0, 0x408128, 0x407e70, 0x405bd0, 0x406738, 0x4053f8, 0x4053f0, 0x4053e8), read
/// from its 32-bit `d3dx9_38.dll`.
#[test]
fn constants_are_the_dlls() {
    let dll = [
        (INV31, 0x3fa0_8421_0000_0000u64),
        (INV63, 0x3f90_4104_2000_0000),
        (INV255, 0x3f70_1010_2000_0000),
        (INV15, 0x3fb1_1111_2000_0000),
        (INV7, 0x3fc2_4924_a000_0000),
        (INV5, 0x3fc9_9999_a000_0000),
        (THIRD, 0x3fd5_5555_6000_0000),
        (TWO_THIRDS, 0x3fe5_5555_6000_0000),
        (INV65535, 0x3ef0_0010_0000_0000),
        (LUM_R, 0x3fcb_3333_4000_0000),
        (LUM_G, 0x3fe6_e48e_8000_0000),
        (LUM_B, 0x3fb2_7525_4000_0000),
    ];
    for (ours, theirs) in dll {
        assert_eq!(f64::from(ours).to_bits(), theirs);
    }
}

#[test]
fn fistp_truncates_and_gives_the_indefinite_value() {
    assert_eq!(fistp(2.9), 2);
    assert_eq!(fistp(-2.9), -2);
    assert_eq!(fistp(f32::NAN), i32::MIN);
    assert_eq!(fistp(3e9), i32::MIN);
}

/// The processor's truncation (x86-64) and the software one agree, on values around the
/// awkward places (halfway cases, cancellation, tiny against large, powers of two).
#[test]
fn processor_and_software_truncation_agree() {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let pick = |r: u64| -> f32 {
        match r % 6 {
            0 => f32::from_bits(r as u32 >> 2 | 0x3c00_0000),
            1 => (r % 1000) as f32 / 255.0,
            2 => 2f32.powi((r % 40) as i32 - 20),
            3 => -f32::from_bits((r >> 8) as u32 & 0x3fff_ffff),
            4 => f32::from_bits(0x3f80_0000 + (r % 5) as u32 - 2),
            _ => (r % 64) as f32 / 63.0 - 0.5,
        }
    };
    let pairs: Vec<(f32, f32)> = (0..200_000).map(|_| (pick(next()), pick(next()))).collect();
    // The software answers, rounding to nearest underneath.
    let soft: Vec<[u32; 4]> = pairs
        .iter()
        .map(|&(a, b)| {
            let q = if b != 0.0 { div_z(a, b).to_bits() } else { 0 };
            [
                add_z(a, b).to_bits(),
                add_z(a, -b).to_bits(),
                mul_z(a, b).to_bits(),
                q,
            ]
        })
        .collect();
    let hard: Vec<[u32; 4]> = {
        let _rz = Rz::new();
        pairs
            .iter()
            .map(|&(a, b)| {
                let q = if b != 0.0 {
                    (Z(a) / Z(b)).0.to_bits()
                } else {
                    0
                };
                [
                    (Z(a) + Z(b)).0.to_bits(),
                    (Z(a) - Z(b)).0.to_bits(),
                    (Z(a) * Z(b)).0.to_bits(),
                    q,
                ]
            })
            .collect()
    };
    for (i, (s, h)) in soft.iter().zip(&hard).enumerate() {
        assert_eq!(s, h, "{:?}", pairs[i]);
    }
}

/// The same in double precision ([`Z53`]), on products and quotients of floats (what the
/// DLL's registers hold) and on values with long significands, plus the store to a float.
#[test]
fn processor_and_software_truncation_agree_in_double() {
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let pick = |r: u64| -> f64 {
        match r % 6 {
            0 => f64::from_bits(r >> 2 | 0x3f00_0000_0000_0000),
            1 => (r % 1000) as f64 / 255.0,
            2 => 2f64.powi((r % 80) as i32 - 40),
            // Long significands from 2^-60 to 2^4 (far from the subnormal range, where the
            // x87 registers' wider exponent would differ from both anyway).
            3 => {
                -f64::from_bits(((r >> 8) & 0x000f_ffff_ffff_ffff) | (0x3c3 + (r >> 2) % 64) << 52)
            }
            4 => f64::from(f32::from_bits(0x3f80_0000 + (r % 5) as u32 - 2)),
            _ => f64::from((r % 64) as f32 / 63.0) * f64::from(0.2125f32),
        }
    };
    let pairs: Vec<(f64, f64)> = (0..200_000).map(|_| (pick(next()), pick(next()))).collect();
    let soft: Vec<[u64; 4]> = pairs
        .iter()
        .map(|&(a, b)| {
            let q = if b != 0.0 { div_z64(a, b).to_bits() } else { 0 };
            [
                add_z64(a, b).to_bits(),
                add_z64(a, -b).to_bits(),
                mul_z64(a, b).to_bits(),
                q,
            ]
        })
        .collect();
    let hard: Vec<[u64; 4]> = {
        let _rz = Rz::new();
        pairs
            .iter()
            .map(|&(a, b)| {
                let q = if b != 0.0 {
                    (Z53(a) / Z53(b)).0.to_bits()
                } else {
                    0
                };
                [
                    (Z53(a) + Z53(b)).0.to_bits(),
                    (Z53(a) - Z53(b)).0.to_bits(),
                    (Z53(a) * Z53(b)).0.to_bits(),
                    q,
                ]
            })
            .collect()
    };
    // The stores to a float: the processor's conversion under the guard and the software one.
    let values: Vec<f64> = pairs.iter().map(|&(a, b)| a * b).collect();
    let stored: Vec<u32> = {
        let _rz = Rz::new();
        values.iter().map(|&v| Z53(v).st().to_bits()).collect()
    };
    for (v, s) in values.iter().zip(&stored) {
        assert_eq!(st_chop(*v).to_bits(), *s, "{v:?}");
    }
    for (i, (s, h)) in soft.iter().zip(&hard).enumerate() {
        assert_eq!(s, h, "{:?}", pairs[i]);
    }
    // The store: 1 + 2^-24 + 2^-40 truncates to 1, rounds to 1 + 2^-23.
    let v = 1.0 + 2f64.powi(-24) + 2f64.powi(-40);
    assert_eq!(st_chop(v), 1.0);
    assert_eq!(v as f32, f32::from_bits(0x3f80_0001));
    assert_eq!(st_chop(-v), -1.0);
    assert_eq!(st_chop(1e300), f32::MAX);
    assert_eq!(st_chop(0.5), 0.5);
}

/// Rounding towards zero, against exact rational arithmetic on the f64 of each pair.
#[test]
fn chopped_operations_truncate() {
    let one_plus = f32::from_bits(0x3f80_0001);
    // 1 + 2^-24 is halfway: nearest rounds to even (1), towards zero gives 1.
    assert_eq!(add_z(1.0, 2f32.powi(-24)), 1.0);
    // 1 + 1.5 * 2^-23 is above 1 + 2^-23: nearest gives 1 + 2^-22, towards zero 1 + 2^-23.
    assert_eq!(add_z(1.0, 1.5 * 2f32.powi(-23)), one_plus);
    // 1 - tiny is below 1: towards zero gives the f32 below 1.
    assert_eq!(add_z(1.0, -1e-30), f32::from_bits(0x3f7f_ffff));
    assert_eq!(add_z(-1.0, 1e-30), -f32::from_bits(0x3f7f_ffff));
    // 1/3 truncated is below the nearest 1/3 (which rounds up).
    assert_eq!(div_z(1.0, 3.0), f32::from_bits(0x3eaa_aaaa));
    assert_eq!(div_z(2.0, 3.0), f32::from_bits(0x3f2a_aaaa));
    assert_eq!(div_z(1.0, 4.0), 0.25);
    assert_eq!(mul_z(one_plus, one_plus), f32::from_bits(0x3f80_0002));
    // (1 - 2^-24)^2 = 1 - 2^-23 + 2^-48: towards zero 1 - 2^-23.
    assert_eq!(
        mul_z(f32::from_bits(0x3f7f_ffff), f32::from_bits(0x3f7f_ffff)),
        f32::from_bits(0x3f7f_fffe)
    );
    // 3 * (1/3 rounded up) is above 1: towards zero gives 1, nearest too; 3 * 0x3eaaaaab
    // = 1 + 2^-24 exactly, below the next f32.
    assert_eq!(mul_z(3.0, f32::from_bits(0x3eaa_aaab)), 1.0);
}
