//! Tests for `dxt`.

use super::*;

#[test]
fn encode565_and_decode565_round_trip() {
    for w in [0u16, 0xffff, 0x1234, 0xf81f, 0x07e0] {
        let c = decode565(w);
        assert_eq!(encode565(&[c[0], c[1], c[2]]), w);
    }
}

#[test]
fn a_transparent_dxt1_block_is_the_dlls_constant() {
    let px = [[0.5, 0.5, 0.5, 0.0]; 16];
    assert_eq!(
        encode_dxt1(&px, false, Precision::Single),
        [0, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    );
}

/// The lookup tables are the DLL's floats (0x4080d4.., 0x408060..).
#[test]
fn tables_are_the_dlls() {
    let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&PD4), [0, 0x3eaa_aaab, 0x3f2a_aaab, 0x3f80_0000]);
    assert_eq!(bits(&PC4), [0x3f80_0000, 0x3f2a_aaab, 0x3eaa_aaab, 0]);
    let (pc8, pd8) = alpha_tables(8);
    assert_eq!(
        bits(&pd8),
        [
            0,
            0x3e12_4925,
            0x3e92_4925,
            0x3edb_6db7,
            0x3f12_4925,
            0x3f36_db6e,
            0x3f5b_6db7,
            0x3f92_4925
        ]
    );
    assert_eq!(
        bits(&pc8),
        [
            0x3f80_0000,
            0x3f5b_6db7,
            0x3f36_db6e,
            0x3f12_4925,
            0x3edb_6db7,
            0x3e92_4925,
            0x3e12_4925,
            0
        ]
    );
    let (pc6, pd6) = alpha_tables(6);
    assert_eq!(
        bits(&pc6[..6]),
        [
            0x3f80_0000,
            0x3f4c_cccd,
            0x3f19_999a,
            0x3ecc_cccd,
            0x3e4c_cccd,
            0
        ]
    );
    assert_eq!(
        bits(&pd6[..6]),
        [
            0,
            0x3e4c_cccd,
            0x3ecc_cccd,
            0x3f19_999a,
            0x3f4c_cccd,
            0x3f80_0000
        ]
    );
}
