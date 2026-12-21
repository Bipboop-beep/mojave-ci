use engine_core::Engine;

/// The CRT atan2 descriptor and argument classes used for pitch and heading.
pub(crate) fn install(e: &mut Engine) {
    e.map(0x011c_2000, 0x1000);
    let at = 0x011c_26a0;
    e.mem.write(at, b"\x05atan2");
    e.mem.write(at + 0xd, &[2, 0x10]);
    for (i, target) in [
        0x00ed_7cbcu32,
        0x00ed_7d38,
        0x00ed_268f,
        0x00ed_7d15,
        0x00ed_7d15,
        0x00ed_7d15,
        0x00ed_268f,
        0x00ed_7d15,
        0x00ed_268d,
        0x00ed_268d,
        0x00ed_26b7,
        0x00ed_268d,
        0x00ed_7d38,
        0x00ed_7d38,
        0x00ed_268f,
        0x00ed_26f6,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u32(at + 0x10 + 4 * i as u32, target);
    }
    e.mem.write(
        0x011c_1d1c,
        &[8, 4, 8, 8, 8, 4, 8, 8, 0, 4, 0xc, 8, 0, 4, 0xc, 8],
    );
}
