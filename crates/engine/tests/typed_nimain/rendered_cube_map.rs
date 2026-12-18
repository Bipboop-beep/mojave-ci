//! Differential tests for `NiRenderedCubeMap` (`gamebryo-031`, 7 functions).

use super::math_world::object_world;
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{rendered_cube_map, NIMAIN};

const CUBE_VTABLE: u32 = 0x0110_102c;
const CUBE_SIZE: u32 = 0x64;

const TEXTURE_CONSTRUCT_STEP: u32 = 0x00a5_f7b0;
const TEXTURE_DESTRUCTOR: u32 = 0x00a5_f800;
const CREATE_2D_BUFFER: u32 = 0x00a8_f260;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;

const DEFAULT_BYTE_41: u32 = 0x011f_4ac0;
const DEFAULT_WORD_44: u32 = 0x011a_b3c8;
const DEFAULT_BYTE_40: u32 = 0x011a_b3c4;

const RENDERER_CREATE_CUBE: u32 = 0x0353_1000;
const DATA_DELETE: u32 = 0x0353_1010;
const REF_DELETE: u32 = 0x0353_1020;

fn setup_cube_world(e: &mut Engine, create_ret: u32) {
    object_world(e);
    e.map(0x011a_b000, 0x1000);
    e.map(CUBE_VTABLE & !0xfff, 0x1000);
    e.mem.set_u32(CUBE_VTABLE, DATA_DELETE);
    e.mem.set_u8(DEFAULT_BYTE_41, 7);
    e.mem.set_u32(DEFAULT_WORD_44, 0x1234);
    e.mem.set_u8(DEFAULT_BYTE_40, 9);
    e.register(TEXTURE_CONSTRUCT_STEP, |_, _| Ret::default());
    e.register(TEXTURE_DESTRUCTOR, |_, _| Ret::default());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(DATA_DELETE, |_, _| Ret::default());
    e.register(REF_DELETE, |_, _| Ret::default());
    e.register_double(RENDERER_CREATE_CUBE, move |_, _| create_ret.into_ret());
    e.register(CREATE_2D_BUFFER, |e, _| e.mem.alloc(0x10).into_ret());
}

#[test]
fn rendered_cube_map_rtti_dimensions_and_lifecycle() {
    Diff::new(entry!(0x00ee_82a0, rendered_cube_map::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    let configure = |diff: Diff| {
        diff.family(&NIMAIN)
            .control_words(&[MAIN_THREAD])
            .setup(|e, _| {
                let this = e.mem.alloc(CUBE_SIZE);
                let face = e.mem.alloc(0x10);
                e.mem.set_u32(face + 8, 256);
                e.mem.set_u32(face + 0x0c, 128);
                e.mem.set_u32(this + 0x4c, face);
                vec![this]
            })
    };
    Diff::new(entry!(0x00ee_8220, rendered_cube_map::get_width(Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_8230, rendered_cube_map::get_height(Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();

    Diff::new(entry!(0x00ee_8240, rendered_cube_map::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[TEXTURE_CONSTRUCT_STEP])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_cube_world(e, 1);
            let this = e.mem.alloc(CUBE_SIZE);
            e.mem.write(this, &[0xcd; 0x64]);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ee_82b0, rendered_cube_map::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[TEXTURE_DESTRUCTOR])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag, Input::Flag])
        .goes_by_address(&[0x00aa_10f0])
        .setup(|e, c| {
            setup_cube_world(e, 1);
            let this = e.mem.alloc(CUBE_SIZE);
            let vt = e.mem.alloc(0x10);
            e.mem.set_u32(vt, DATA_DELETE);
            e.mem.set_u32(vt + 4, REF_DELETE);
            if c.word(0) != 0 {
                for face in 0..6u32 {
                    let obj = e.mem.alloc(0x10);
                    e.mem.set_u32(obj, vt);
                    e.mem.set_u32(obj + 4, if face % 2 == 0 { 1 } else { 2 });
                    e.mem.set_u32(this + 0x4c + 4 * face, obj);
                }
                let buf = e.mem.alloc(0x10);
                e.mem.set_u32(buf, vt);
                e.mem.set_u32(buf + 4, 1);
                e.mem.set_u32(this + 0x30, buf);
            }
            if c.word(1) != 0 {
                let data = e.mem.alloc(8);
                e.mem.set_u32(data, vt);
                e.mem.set_u32(this + 0x24, data);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ee_8440,
        rendered_cube_map::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TEXTURE_DESTRUCTOR, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_cube_world(e, 1);
        let this = e.mem.alloc(CUBE_SIZE);
        vec![this, c.word(0)]
    })
    .goes_by_address(&[0x00aa_10f0])
    .run()
    .assert_same();
}

#[test]
fn rendered_cube_map_create() {
    Diff::new(entry!(
        0x00ee_8330,
        rendered_cube_map::create(u32, Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TEXTURE_CONSTRUCT_STEP, CREATE_2D_BUFFER, NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 0x100])])
    .setup(|e, c| {
        setup_cube_world(e, c.word(1));
        let (size, has_r) = match c.word(0) {
            0 => (64, false),
            1 => (0, true),
            2 => (48, true),
            _ => (64, true),
        };
        let renderer = if has_r {
            let r = e.mem.alloc(8);
            let vt = e.mem.alloc(0x160);
            e.mem.set_u32(vt + 0x148, RENDERER_CREATE_CUBE);
            e.mem.set_u32(r, vt);
            r
        } else {
            0
        };
        let fmt = e.mem.alloc(12);
        for i in 0..3 {
            e.mem.set_u32(fmt + 4 * i, 0x100 + i);
        }
        vec![size, renderer, fmt]
    })
    .run()
    .assert_same();
}
