//! Tests for `format`.

use super::*;

#[test]
fn sixteen_bit_pixels_widen_exactly_at_the_ends() {
    let f = format(d3dfmt::R5G6B5).unwrap();
    let white = 0xFFFFu16.to_le_bytes();
    let red = 0xF800u16.to_le_bytes();
    let bytes = [white, red].concat();
    assert_eq!(
        &*convert(&f, 2, 1, &bytes),
        &[255, 255, 255, 255, 0, 0, 255, 255]
    );
    let a = format(d3dfmt::A4R4G4B4).unwrap();
    assert_eq!(
        &*convert(&a, 1, 1, &0x7F00u16.to_le_bytes()),
        &[0, 0, 255, 119]
    );
}

#[test]
fn block_formats_lay_out_by_block_rows() {
    let f = format(d3dfmt::DXT5).unwrap();
    assert_eq!(level_layout(&f, 256, 128), (64 * 16, 32));
    assert_eq!(level_layout(&f, 2, 1), (16, 1));
    let d = format(d3dfmt::DXT1).unwrap();
    assert_eq!(level_layout(&d, 8, 8), (16, 2));
}

fn decode_bc(d3d: u32, width: u32, height: u32, bytes: &[u8]) -> Vec<u8> {
    convert(&format_for(d3d, false).unwrap(), width, height, bytes).into_owned()
}

/// Two 565 endpoints followed by sixteen two-bit indices, least significant first.
fn bc1(w0: u16, w1: u16, indices: [u8; 16]) -> Vec<u8> {
    let mut b = [w0, w1]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect::<Vec<u8>>();
    let bits = indices
        .iter()
        .enumerate()
        .fold(0u32, |acc, (i, &v)| acc | (u32::from(v & 3) << (2 * i)));
    b.extend_from_slice(&bits.to_le_bytes());
    b
}

#[test]
fn without_block_compression_dxt_is_decoded_and_the_game_keeps_its_layout() {
    for (d3d, wgpu, gpu_bytes) in [
        (d3dfmt::DXT1, wgpu::TextureFormat::Rgba8Unorm, 4),
        (d3dfmt::DXT2, wgpu::TextureFormat::Rgba8Unorm, 4),
        (d3dfmt::DXT3, wgpu::TextureFormat::Rgba8Unorm, 4),
        (d3dfmt::DXT4, wgpu::TextureFormat::Rgba8Unorm, 4),
        (d3dfmt::DXT5, wgpu::TextureFormat::Rgba8Unorm, 4),
        (d3dfmt::ATI1, wgpu::TextureFormat::R8Unorm, 1),
        (d3dfmt::ATI2, wgpu::TextureFormat::Rg8Unorm, 2),
    ] {
        let f = format_for(d3d, false).unwrap();
        assert_eq!(f.wgpu, wgpu);
        assert!(f.block && !f.gpu_block(), "{d3d:#x}");
        assert_eq!(f.gpu_bytes(), gpu_bytes);
        // The game's bytes still lay out by blocks; the upload does not.
        assert_eq!(level_layout(&f, 16, 8), (4 * f.bytes, 2));
        assert_eq!(uploaded_layout(&f, 16, 8), (16 * gpu_bytes, 8));
        // With the feature, the same format keeps its blocks.
        let native = format_for(d3d, true).unwrap();
        assert!(native.gpu_block());
        assert_eq!(f.native(), native.wgpu);
        assert_eq!(f.fix, native.fix);
    }
    // 8x8 DXT1: four blocks of eight bytes, 256 RGBA bytes.
    let f = format_for(d3dfmt::DXT1, false).unwrap();
    let level = vec![0u8; 4 * 8];
    assert_eq!(convert(&f, 8, 8, &level).len(), 8 * 8 * 4);
}

#[test]
fn dxt1_keeps_its_transparent_black_and_bc2_bc3_always_have_four_colours() {
    // Black then white: DXT1's rule is off (the first endpoint is not above the second),
    // so its last index is a transparent black; BC2/3's colour block has four colours.
    let block = bc1(0x0000, 0xffff, [0, 2, 3, 0].repeat(4).try_into().unwrap());
    let dxt1 = bc1_colours(&block, true);
    assert_eq!(dxt1[0], [0, 0, 0, 255], "the first endpoint");
    assert_eq!(dxt1[1], [127, 127, 127, 255], "the half between them");
    assert_eq!(dxt1[2], [0, 0, 0, 0], "the transparent black");
    let four = bc1_colours(&block, false);
    assert_eq!(four[2], [170, 170, 170, 255], "two thirds, opaque");
}

#[test]
fn dxt2_and_dxt3_have_explicit_alpha_and_dxt5_interpolated_alpha() {
    let mut block = vec![0x0f, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x00];
    block.extend(bc1(0xffff, 0x0000, [0; 16]));
    for d3d in [d3dfmt::DXT2, d3dfmt::DXT3] {
        let px = decode_bc(d3d, 4, 4, &block);
        assert_eq!(&px[..3], &[255, 255, 255]);
        assert_eq!(
            (px[3], px[4 * 4 + 3]),
            (255, 0),
            "the nibbles 15 and 0: {d3d:#x}"
        );
    }
    // DXT5: a0 255 (above a1 0), so eight values, and the block's indices.
    let mut block = vec![255, 0, 0x08, 0, 0, 0, 0, 0];
    block.extend(bc1(0xffff, 0x0000, [0; 16]));
    let px = decode_bc(d3dfmt::DXT5, 4, 4, &block);
    assert_eq!(&px[3], &255, "index 0 is the first end alpha");
    // Texel 1, index 1: the second end alpha, 0.
    assert_eq!(px[4 + 3], 0);
    assert_eq!(&px[..3], &[255, 255, 255]);
}

/// `a0` above `a1`: six values between them; else four, then clear and white.
#[test]
fn bc4_has_eight_values_or_six_and_clear_and_white() {
    // Three bits per texel starting at byte two.
    let eight = bc4_values(&[255, 0, 0b011_001_000, 0, 0, 0, 0, 0]);
    assert_eq!(&eight[..3], &[255, 0, 182]);
    // The remaining six bytes store the sixteen indices.
    let six = |bits: u64| {
        let mut b = vec![100, 200];
        b.extend_from_slice(&bits.to_le_bytes()[..6]);
        bc4_values(&b)
    };
    assert_eq!(six(0)[1], 100, "index 0 is the first end alpha");
    assert_eq!(
        six(0b010)[0],
        120,
        "index 2: one of five steps from 100 to 200"
    );
    // Texel 4's three bits start at bit 12 (a texel and a half in).
    assert_eq!(six(0b001 << 12)[4], 200, "index 1: the second end alpha");
    assert_eq!(six(0b110 << 12)[4], 0, "index 6: clear");
    assert_eq!(six(0b111 << 12)[4], 255, "index 7: white");
    // BC5: two channels, red and green blocks.
    let mut bc5 = vec![0u8; 16];
    bc5[..8].copy_from_slice(&[255, 0, 0, 0, 0, 0, 0, 0]);
    bc5[8..].copy_from_slice(&[0, 255, 0, 0, 0, 0, 0, 0]);
    assert_eq!(decode_bc(d3dfmt::ATI2, 1, 1, &bc5), vec![255, 0]);
}

/// A 1x1 level keeps its block's top left; a 2x1 two of the four; a 6x6 is cropped from four.
#[test]
fn levels_smaller_than_their_blocks_keep_their_own_pixels() {
    let white = bc1(0xffff, 0x0000, [0; 16]);
    assert_eq!(
        decode_bc(d3dfmt::DXT1, 1, 1, &white),
        vec![255, 255, 255, 255]
    );
    assert_eq!(decode_bc(d3dfmt::DXT1, 2, 1, &white), vec![255; 8]);
    let red = bc1(0xf800, 0, [0; 16]);
    let green = bc1(0x07e0, 0, [0; 16]);
    let blue = bc1(0x001f, 0, [0; 16]);
    let px = decode_bc(d3dfmt::DXT1, 6, 6, &[white, red, green, blue].concat());
    assert_eq!(px.len(), 6 * 6 * 4);
    for (i, p) in px.chunks_exact(4).enumerate() {
        let expected = match (i % 6 < 4, i / 6 < 4) {
            (true, true) => [255; 4],
            (false, true) => [255, 0, 0, 255],
            (true, false) => [0, 255, 0, 255],
            (false, false) => [0, 0, 255, 255],
        };
        assert_eq!(p, expected, "texel {i}");
    }
}

#[test]
fn the_back_buffer_format_has_no_alpha() {
    let f = format(d3dfmt::X8R8G8B8).unwrap();
    assert!(f.opaque);
    assert_eq!(f.wgpu, wgpu::TextureFormat::Bgra8Unorm);
    assert_eq!(f.fix, fix::OPAQUE);
}
