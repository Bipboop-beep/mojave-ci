//! Differential tests for `NiRenderedTexture` (`gamebryo-031`, 6 functions).

use super::math_world::object_world;
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{rendered_texture, NIMAIN};

const RENDERED_TEXTURE_VTABLE: u32 = 0x0109_df8c;
const RENDERED_TEXTURE_SIZE: u32 = 0x48;

const TEXTURE_CONSTRUCT_STEP: u32 = 0x00a5_f7b0;
const TEXTURE_DESTRUCTOR: u32 = 0x00a5_f800;
const CREATE_2D_BUFFER: u32 = 0x00a8_f260;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;

const FORCE_D3D_FORMAT: u32 = 0x011f_4ac0;
const FORCED_D3D_FORMAT: u32 = 0x011a_b3c8;
const RENDERED_TEXTURE_FLAG: u32 = 0x011a_b3c4;

const RENDERER_FLAGS_FN: u32 = 0x0352_1000;
const RENDERER_CREATE_FN: u32 = 0x0352_1010;
const TEX_DELETE_FN: u32 = 0x0352_1020;
const REF_DELETE_FN: u32 = 0x0352_1030;

fn setup_world(e: &mut Engine, flags: u32, created: bool) {
    object_world(e);
    e.map(0x011a_b000, 0x1000);
    e.map(RENDERED_TEXTURE_VTABLE & !0xfff, 0x1000);
    e.mem.set_u32(RENDERED_TEXTURE_VTABLE, TEX_DELETE_FN);
    e.mem.set_u8(FORCE_D3D_FORMAT, 1);
    e.mem.set_u32(FORCED_D3D_FORMAT, 0x15);
    e.mem.set_u8(RENDERED_TEXTURE_FLAG, 1);
    e.register(TEXTURE_CONSTRUCT_STEP, |_, _| Ret::default());
    e.register(TEXTURE_DESTRUCTOR, |_, _| Ret::default());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(TEX_DELETE_FN, |_, _| Ret::default());
    e.register(REF_DELETE_FN, |_, _| Ret::default());
    e.register_double(RENDERER_FLAGS_FN, move |_, _| flags.into_ret());
    e.register_double(RENDERER_CREATE_FN, move |_, _| {
        u32::from(created).into_ret()
    });
    e.register(CREATE_2D_BUFFER, |e, _| {
        let buf = e.mem.alloc(0x14);
        buf.into_ret()
    });
}

#[test]
fn rendered_texture_rtti_construct_dimensions_and_destructor() {
    Diff::new(entry!(0x00a7_fbd0, rendered_texture::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_fb80, rendered_texture::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[TEXTURE_CONSTRUCT_STEP])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_world(e, 0, true);
            let this = e.mem.alloc(RENDERED_TEXTURE_SIZE);
            e.mem.write(this, &[0xcc; 0x48]);
            vec![this]
        })
        .run()
        .assert_same();

    let configure = |diff: Diff| {
        diff.family(&NIMAIN)
            .control_words(&[MAIN_THREAD])
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                let this = e.mem.alloc(RENDERED_TEXTURE_SIZE);
                if c.word(0) != 0 {
                    let buf = e.mem.alloc(0x14);
                    e.mem.set_u32(buf + 8, 640);
                    e.mem.set_u32(buf + 0x0c, 480);
                    e.mem.set_u32(this + 0x30, buf);
                }
                vec![this]
            })
    };
    Diff::new(entry!(0x00a7_fbe0, rendered_texture::get_width(Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a7_fbf0, rendered_texture::get_height(Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_fd30,
        rendered_texture::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TEXTURE_DESTRUCTOR, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1]), Input::Flag, Input::Flag])
    .goes_by_address(&[0x00aa_10f0])
    .setup(|e, c| {
        setup_world(e, 0, true);
        let this = e.mem.alloc(RENDERED_TEXTURE_SIZE);
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt, TEX_DELETE_FN);
        e.mem.set_u32(vt + 4, REF_DELETE_FN);
        if c.word(1) != 0 {
            let buf = e.mem.alloc(0x10);
            e.mem.set_u32(buf, vt);
            e.mem.set_u32(buf + 4, 1);
            e.mem.set_u32(this + 0x30, buf);
        }
        if c.word(2) != 0 {
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, vt);
            e.mem.set_u32(this + 0x24, data);
        }
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn rendered_texture_create() {
    Diff::new(entry!(
        0x00a7_fc00,
        rendered_texture::create(u32, u32, u32, Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TEXTURE_CONSTRUCT_STEP, CREATE_2D_BUFFER, NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, c| {
        let (w, h, flags, has_r) = match c.word(0) {
            0 => (64, 64, 0, false),
            1 => (256, 128, 0, true),
            2 => (300, 128, 0, true),
            3 => (300, 128, 8, true),
            4 => (300, 0, 4, true),
            _ => (64, 64, 0, true),
        };
        setup_world(e, flags, c.word(1) != 0);
        let renderer = if has_r {
            let r = e.mem.alloc(8);
            let vt = e.mem.alloc(0x150);
            e.mem.set_u32(vt + 0xa0, RENDERER_FLAGS_FN);
            e.mem.set_u32(vt + 0x140, RENDERER_CREATE_FN);
            e.mem.set_u32(r, vt);
            r
        } else {
            0
        };
        let fmt = e.mem.alloc(12);
        e.mem.set_u32(fmt, 7);
        e.mem.set_u32(fmt + 4, 8);
        e.mem.set_u32(fmt + 8, 9);
        vec![0, w, h, renderer, fmt, 4, 0x55, 0x66]
    })
    .run()
    .assert_same();
}
