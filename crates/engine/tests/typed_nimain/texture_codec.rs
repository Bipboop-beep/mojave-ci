//! Differential tests for `NiTextureCodec` (`00a8b5e0`, `00a8b8c0`, `00a8bdf0`, `00a8be70`).

use super::math_world::object_world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::texture_codec::{self, NiTextureCodec};
use engine_typed::nimain::NIMAIN;

const NI_NEW: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const MEMCPY: u32 = 0x00ec_44d0;
const DECODER_DXT1_COLOR: u32 = 0x00a8_bab0;
const DECODER_DXT3_ALPHA: u32 = 0x00a8_b4b0;
const EXPANDED_FORMAT: u32 = 0x011a_a2a0;
const FAKE_ALPHA: u32 = 0x00ff_3140;
const FAKE_COLOR: u32 = 0x00ff_3144;

fn register_memcpy(e: &mut Engine) {
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
}

#[test]
fn texture_codec_block_decoders_and_expand() {
    Diff::new(entry!(
        0x00a8_b5e0,
        texture_codec::decode_interpolated_alpha_block(Ptr<NiTextureCodec>, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = e.mem.alloc(0x210);
        let src = e.mem.alloc(0x10);
        let bytes = if c.word(0) != 0 {
            [0xf0u8, 0x10, 0x88, 0xc6, 0xfa, 0x12, 0x34, 0x56]
        } else {
            [0x10u8, 0x50, 0x88, 0xc6, 0xfa, 0xfe, 0xdc, 0xba]
        };
        e.mem.write(src, &bytes);
        e.mem.set_u32(this + 8, src);
        let out = e.mem.alloc(0x44);
        vec![this, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_b8c0,
        texture_codec::decode_four_color_block(Ptr<NiTextureCodec>, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        let this = e.mem.alloc(0x210);
        let src = e.mem.alloc(0x10);
        e.mem
            .write(src, &[0xff, 0xff, 0x1f, 0x04, 0xe4, 0x1b, 0x4e, 0xb1]);
        e.mem.set_u32(this + 8, src);
        let out = e.mem.alloc(0x40);
        vec![this, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_bdf0,
        texture_codec::decode_partial_block(Ptr<NiTextureCodec>, u32, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MEMCPY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Of(&[1, 3]), Input::Of(&[1, 2])])
    .setup(|e, c| {
        register_memcpy(e);
        e.register(FAKE_ALPHA, |e, a| {
            for i in 0..16u32 {
                e.mem.set_u8(a[1] + i * 4, 0xaa);
            }
            Ret::default()
        });
        e.register(FAKE_COLOR, |e, a| {
            for i in 0..16u32 {
                e.mem.set_u8(a[1] + i * 4, (i + 1) as u8);
            }
            Ret::default()
        });
        let this = e.mem.alloc(0x210);
        e.mem
            .set_u32(this, if c.word(0) != 0 { FAKE_ALPHA } else { 0 });
        e.mem.set_u32(this + 4, FAKE_COLOR);
        e.mem.set_u32(this + 0x0c, 0x20);
        let dest = e.mem.alloc(0x80);
        vec![this, dest, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_be70,
        texture_codec::expand_compressed_data(Ptr<NiTextureCodec>, Ptr) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_NEW,
        NI_ALLOC,
        MEMCPY,
        DECODER_DXT1_COLOR,
        DECODER_DXT3_ALPHA,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[3, 4, 5, 6])])
    .setup(|e, c| {
        object_world(e);
        e.map(0x011a_a000, 0x1000);
        e.mem.set_u8(EXPANDED_FORMAT + 1, 32);
        e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        register_memcpy(e);
        e.register(DECODER_DXT1_COLOR, |e, a| {
            let s = e.mem.u32(a[0] + 8);
            e.mem.set_u32(a[0] + 8, s + 8);
            e.mem.set_u32(a[1], 0x1122_3344);
            Ret::default()
        });
        e.register(DECODER_DXT3_ALPHA, |e, a| {
            let s = e.mem.u32(a[0] + 8);
            e.mem.set_u32(a[0] + 8, s + 8);
            e.mem.set_u8(a[1], 0xcc);
            Ret::default()
        });
        let this = e.mem.alloc(0x210);
        let src = e.mem.alloc(0x74);
        e.mem.set_u32(src + 0x0c, c.word(0));
        let pixels = e.mem.alloc(0x200);
        for i in 0..0x200u32 {
            e.mem.set_u8(pixels + i, (i & 0xff) as u8);
        }
        let widths = e.mem.alloc(8);
        let heights = e.mem.alloc(8);
        let offsets = e.mem.alloc(12);
        e.mem.set_u32(widths, 6);
        e.mem.set_u32(widths + 4, 3);
        e.mem.set_u32(heights, 5);
        e.mem.set_u32(heights + 4, 2);
        e.mem.set_u32(offsets, 0);
        e.mem.set_u32(offsets + 4, 0x40);
        e.mem.set_u32(offsets + 8, 0x60);
        e.mem.set_u32(src + 0x50, pixels);
        e.mem.set_u32(src + 0x54, widths);
        e.mem.set_u32(src + 0x58, heights);
        e.mem.set_u32(src + 0x5c, offsets);
        e.mem.set_u32(src + 0x60, 2);
        e.mem.set_u32(src + 0x6c, 1);
        vec![this, src]
    })
    .run()
    .assert_same();
}
