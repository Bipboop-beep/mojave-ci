//! Tests for `layer3`.

use super::*;

#[test]
fn imdct_matches_the_formula() {
    let c = computed();
    let input: Vec<f64> = (0..18).map(|k| ((k * 7 + 3) % 11) as f64 - 5.0).collect();
    for bt in [0u8, 1, 2, 3] {
        let mut z = [0.0; 36];
        if bt == 2 {
            imdct_short(c, &input, &mut z);
        } else {
            imdct_long(c, &input, bt, &mut z);
        }
        let expected = reference::subband(&input, bt);
        for i in 0..36 {
            assert!((z[i] - expected[i]).abs() < 1e-9, "type {bt} [{i}]");
        }
    }
}

/// The boundaries Windows' Fraunhofer decoder uses (each confirmed on
/// a test stream decoded by both).
#[test]
fn window_switching_regions() {
    let header = |bytes: [u8; 4]| FrameHeader::parse(bytes).unwrap();
    let mpeg1 = header([0xFF, 0xFB, 0x90, 0x00]); // 44.1 kHz
    let mpeg2 = header([0xFF, 0xF3, 0x80, 0x00]); // 22.05 kHz
    let mpeg25 = header([0xFF, 0xE3, 0x88, 0x00]); // 8 kHz
    let region = |h: &FrameHeader, block_type: u8, mixed_block: bool| {
        let g = Granule {
            window_switching: true,
            block_type,
            mixed_block,
            ..Granule::default()
        };
        window_switching_region1(&g, tables::bands_for(h), h.is_lsf())
    };
    assert_eq!(region(&mpeg1, 2, false), 36);
    assert_eq!(region(&mpeg1, 2, true), 36);
    assert_eq!(region(&mpeg1, 1, false), 36);
    assert_eq!(region(&mpeg2, 2, false), 36);
    assert_eq!(region(&mpeg2, 2, true), 48);
    assert_eq!(region(&mpeg2, 3, false), 54);
    assert_eq!(region(&mpeg25, 2, false), 72);
    assert_eq!(region(&mpeg25, 2, true), 96);
    assert_eq!(region(&mpeg25, 1, false), 108);
}

#[test]
fn mpeg2_scale_factor_sizes() {
    // scalefac_compress 0x1F3 = 499 -> table 1: (99 >> 2) = 24 -> 4, 4;
    // 99 % 4 = 3.
    let bytes = [0u8; 16];
    let mut g = Granule {
        scalefac_compress: 499,
        ..Granule::default()
    };
    let mut r = BitReader::new(&bytes);
    read_scalefactors_lsf(&mut r, &mut g, false);
    // 6 x 4 + 5 x 4 + 7 x 3 + 3 x 0 bits.
    assert_eq!(r.position(), 24 + 20 + 21);
    assert!(!g.preflag);
    // 511: table 2, slen 3 and 2, preflag on.
    g.scalefac_compress = 511;
    let mut r = BitReader::new(&bytes);
    read_scalefactors_lsf(&mut r, &mut g, false);
    assert_eq!(r.position(), 11 * 3 + 10 * 2);
    assert!(g.preflag);
    // Intensity stereo's right channel, short blocks: 2 * 179 + 1 ->
    // table 3: 179 / 36 = 4, 35 / 6 = 5, 35 % 6 = 5.
    g.scalefac_compress = 359;
    g.window_switching = true;
    g.block_type = 2;
    let mut r = BitReader::new(&bytes);
    let sf = read_scalefactors_lsf(&mut r, &mut g, true);
    assert_eq!(r.position(), 12 * 4 + 12 * 5 + 12 * 5);
    // All zeros: not the largest value, so intensity coded.
    assert!(!sf.illegal_short[0][0]);
    // Table 5 (2 * 250 + 1): no preflag for the right channel (mpg123
    // sets one; Windows' Fraunhofer decoder doesn't, checked on a test
    // stream).
    g.scalefac_compress = 501;
    g.preflag = true;
    let mut r = BitReader::new(&bytes);
    read_scalefactors_lsf(&mut r, &mut g, true);
    assert!(!g.preflag);
}
