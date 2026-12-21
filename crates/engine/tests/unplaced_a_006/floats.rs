pub(super) const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

/// Fractional, asymmetric, signed-zero, subnormal, quiet-NaN and signaling-NaN float bits.
pub(super) const FLOAT_BITS: &[u32] = &[
    0x3fb0_0000, // 1.375
    0xc028_0000, // -2.625
    0x3ea0_0000, // 0.3125
    0x3e2a_aaab, // ~1/6
    0x8000_0000, // -0.0
    0x0000_0001, // smallest positive subnormal
    0x7fc0_1234, // qNaN
    0x7f80_0001, // +sNaN
    0xff80_0007, // -sNaN
];
