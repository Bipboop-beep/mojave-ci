//! Differential tests for `NiTexture` (`00a62670`, `00a62690`, `00a62a10`, `00a62a40`).

use super::math_world::{all_viewer_doubles, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{texture, NIMAIN};

const BUILDER_POINTER: u32 = 0x011a_9600;
const COLOR_CACHE: u32 = 0x011f_4514;
const BUILD_COLOR_TEXTURE: u32 = 0x00a6_2330;
const SLOT_ASSIGN: u32 = 0x00a5_f860;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const CUSTOM_BUILDER: u32 = 0x00ff_3120;

#[test]
fn texture_memory_size_fallback_cache_and_viewer_strings() {
    Diff::new(entry!(0x00a6_2670, texture::get_memory_size(Ptr) -> u32))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let this = e.mem.alloc(0x30);
            if c.word(0) != 0 {
                let data = e.mem.alloc(0x60);
                e.mem
                    .set_u32(data + 0x0c, if c.word(0) == 1 { 64 } else { 0x1000_0003 });
                e.mem.set_u32(data + 0x10, 32);
                e.mem
                    .set_u8(data + 0x15, if c.word(0) == 1 { 32 } else { 24 });
                e.mem.set_u32(this + 0x24, data);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_2690, texture::cached_color_texture(u32, u32) -> u32))
        .family(&NIMAIN)
        .goes_by_address(&[SLOT_ASSIGN])
        .control_words(&[MAIN_THREAD])
        .inputs(&[
            Input::Of(&[
                0x8000_0000,
                0x8000_0001,
                0x8000_0002,
                0x8000_0003,
                0x8000_0004,
                0x8000_0005,
                0x8000_0006,
                0x8000_0007,
                0x8000_0008,
                0x8000_0009,
                0x8000_000a,
            ]),
            Input::Flag,
        ])
        .setup(|e, c| {
            object_world(e);
            e.register(BUILD_COLOR_TEXTURE, |_, a| (0x4400_0000 + a[3]).into_ret());
            e.register(SLOT_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            let req = c.word(0);
            let idx = req & 0x7fff_ffff;
            if c.word(1) != 0 && idx < 10 {
                e.mem.set_u32(COLOR_CACHE + idx * 4, 0x3333_0000 + idx);
            }
            vec![0x1111, req]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_2a10, texture::request_color_texture(u32, u32) -> u32))
        .family(&NIMAIN)
        .goes_by_address(&[SLOT_ASSIGN])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 5, 0x8000_0001, 0x8000_000b]), Input::Flag])
        .setup(|e, c| {
            object_world(e);
            e.map(0x011a_9000, 0x1000);
            e.register(BUILD_COLOR_TEXTURE, |_, a| (0x4500_0000 + a[3]).into_ret());
            e.register(SLOT_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register(CUSTOM_BUILDER, |_, a| (a[0] ^ a[1]).into_ret());
            e.mem.set_u32(
                BUILDER_POINTER,
                if c.word(1) != 0 { CUSTOM_BUILDER } else { 0 },
            );
            vec![0x2222, c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_2a40, texture::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[ARRAY_SET_AT, 0x00aa_1070])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            all_viewer_doubles(e);
            let this = e.mem.alloc(0x30);
            if c.word(0) != 0 {
                let data = e.mem.alloc(0x60);
                e.mem.set_u8(data + 0x5b, 0x9c);
                e.mem.set_u32(this + 0x24, data);
            }
            let strings = make_viewer_strings(e, 1, 3);
            vec![this, strings]
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
}
