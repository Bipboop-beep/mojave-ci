//! Validate the DDS header and decode the first DXT1 level into clipped RGBA pixels.

/// A DXT1 (BC1) image's pixels as RGBA, `w` by `h` (the first level of a DDS file's data).
pub fn decode_dxt1(data: &[u8], w: u32, h: u32) -> Option<Vec<u8>> {
    let mut out = vec![0u8; (w * h * 4) as usize];
    let (bw, bh) = (w.div_ceil(4), h.div_ceil(4));
    for by in 0..bh {
        for bx in 0..bw {
            let at = ((by * bw + bx) * 8) as usize;
            let b = data.get(at..at + 8)?;
            let c0 = u16::from_le_bytes([b[0], b[1]]);
            let c1 = u16::from_le_bytes([b[2], b[3]]);
            let rgb = |c: u16| {
                let r = ((c >> 11) & 31) as u32;
                let g = ((c >> 5) & 63) as u32;
                let bl = (c & 31) as u32;
                [
                    (r * 255 + 15) / 31,
                    (g * 255 + 31) / 63,
                    (bl * 255 + 15) / 31,
                ]
            };
            let (p0, p1) = (rgb(c0), rgb(c1));
            let mix = |a: u32, b: u32, n: u32, d: u32| (a * (d - n) + b * n) / d;
            let pal: [[u32; 4]; 4] = if c0 > c1 {
                [
                    [p0[0], p0[1], p0[2], 255],
                    [p1[0], p1[1], p1[2], 255],
                    [
                        mix(p0[0], p1[0], 1, 3),
                        mix(p0[1], p1[1], 1, 3),
                        mix(p0[2], p1[2], 1, 3),
                        255,
                    ],
                    [
                        mix(p0[0], p1[0], 2, 3),
                        mix(p0[1], p1[1], 2, 3),
                        mix(p0[2], p1[2], 2, 3),
                        255,
                    ],
                ]
            } else {
                [
                    [p0[0], p0[1], p0[2], 255],
                    [p1[0], p1[1], p1[2], 255],
                    [
                        mix(p0[0], p1[0], 1, 2),
                        mix(p0[1], p1[1], 1, 2),
                        mix(p0[2], p1[2], 1, 2),
                        255,
                    ],
                    [0, 0, 0, 0],
                ]
            };
            let bits = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
            for i in 0..16 {
                let (x, y) = (bx * 4 + i % 4, by * 4 + i / 4);
                if x >= w || y >= h {
                    continue;
                }
                let p = pal[((bits >> (2 * i)) & 3) as usize];
                let o = ((y * w + x) * 4) as usize;
                for c in 0..4 {
                    out[o + c] = p[c] as u8;
                }
            }
        }
    }
    Some(out)
}

/// A DDS file's first level: width, height and RGBA pixels, for the DXT1 files the terminal uses.
pub fn dds_rgba(dds: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let u32_at = |o: usize| Some(u32::from_le_bytes(dds.get(o..o + 4)?.try_into().ok()?));
    if dds.get(0..4)? != b"DDS " {
        return None;
    }
    let (h, w) = (u32_at(12)?, u32_at(16)?);
    if dds.get(84..88)? != b"DXT1" {
        return None;
    }
    Some((w, h, decode_dxt1(dds.get(128..)?, w, h)?))
}

#[cfg(test)]
mod tests {
    use super::dds_rgba;

    #[test]
    fn dxt1_selectors_edges_and_header_checks() {
        let mut dds = vec![0; 128];
        dds[..4].copy_from_slice(b"DDS ");
        dds[12] = 1;
        dds[16] = 4;
        dds[84..88].copy_from_slice(b"DXT1");
        dds.extend([0, 248, 31, 0, 0xe4, 0, 0, 0]);
        assert_eq!(
            dds_rgba(&dds),
            Some((
                4,
                1,
                vec![255, 0, 0, 255, 0, 0, 255, 255, 170, 0, 85, 255, 85, 0, 170, 255]
            ))
        );
        dds[128..132].copy_from_slice(&[31, 0, 0, 248]);
        assert_eq!(
            dds_rgba(&dds),
            Some((
                4,
                1,
                vec![0, 0, 255, 255, 255, 0, 0, 255, 127, 0, 127, 255, 0, 0, 0, 0]
            ))
        );
        dds[130..132].copy_from_slice(&[31, 0]);
        assert_eq!(&dds_rgba(&dds).unwrap().2[12..], &[0, 0, 0, 0]);
        dds[16] = 5;
        dds.extend([224, 7, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            dds_rgba(&dds),
            Some((
                5,
                1,
                vec![0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 0, 0, 0, 255, 0, 255]
            ))
        );
        assert_eq!(dds_rgba(&dds[..143]), None);
        dds[0] = 0;
        assert_eq!(dds_rgba(&dds), None);
        dds[0] = b'D';
        dds[87] = b'5';
        assert_eq!(dds_rgba(&dds), None);
    }
}
