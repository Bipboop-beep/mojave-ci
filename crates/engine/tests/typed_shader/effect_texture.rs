use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{effect_texture, SHADER};

use effect_texture::ImageSpaceTexture;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

fn rig(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(VECTOR_CONSTRUCT, |e, a| {
        for index in 0..a[2] {
            e.mem.set_u32(a[0] + a[1] * index, 0);
        }
        Ret::default()
    });
    e.register(BS_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(PASS_DELETE_00E80190, |_, _| Ret::default());
    e.register(STAGE_DELETE_00E7ECD0, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(REFERENCE_DELETE, |_, _| Ret::default());
    e.put_vtable(REFERENCE_VTABLE, &[0, REFERENCE_DELETE]);
}

fn object(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x70);
    e.mem.set_u32(object, REFERENCE_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

const RENDERED_TEXTURE_GET_TEXTURE_004BC320: u32 = 0x004b_c320;

const TEXTURE_MANAGER_011F91A8: u32 = 0x011f_91a8;

const RENDERER_011F9508: u32 = 0x011f_9508;

const BORROW_RENDERED_00B6E110: u32 = 0x00b6_e110;

const TEXTURE_MANAGER_RETURN_00B6DA10: u32 = 0x00b6_da10;

const STAGE_SET_MODE_00E7DE90: u32 = 0x00e7_de90;

const STAGE_SET_FILTER_MODE_00E7DEF0: u32 = 0x00e7_def0;

fn engine(e: &mut Engine, rendered: u8, borrowed: u8) -> (Ptr<ImageSpaceTexture>, u32) {
    rig(e);
    e.register(RENDERED_TEXTURE_GET_TEXTURE_004BC320, |_, a| {
        (a[0] + 0x100).into_ret()
    });
    e.register(TEXTURE_MANAGER_RETURN_00B6DA10, |_, _| Ret::default());
    e.register(STAGE_SET_MODE_00E7DE90, |_, _| Ret::default());
    e.register(STAGE_SET_FILTER_MODE_00E7DEF0, |_, _| Ret::default());
    e.map(0x011f_9000, 0x1000);
    e.set_global(TEXTURE_MANAGER_011F91A8, 0x0e60_0000u32);
    e.set_global(RENDERER_011F9508, 0x0e61_0000u32);
    let held = object(e, 1);
    let this = e.new_object::<ImageSpaceTexture>();
    e.set(this, ImageSpaceTexture::bIsRenderedTexture, rendered);
    e.set(this, ImageSpaceTexture::bIsTextureBorrowed, borrowed);
    e.set(this, ImageSpaceTexture::pTexture, held);
    e.set(this, ImageSpaceTexture::iFilterMode, 3);
    e.set(this, ImageSpaceTexture::iClampMode, 2);
    (this, held)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn texture() {
    Diff::new(entry!(
        0x00ba_3780,
        effect_texture::texture(Ptr<ImageSpaceTexture>) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _held) = engine(e, 1, 0);
        args![this].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_3780,
        effect_texture::texture(Ptr<ImageSpaceTexture>) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _held) = engine(e, 1, 0);
        e.set(this, ImageSpaceTexture::bIsRenderedTexture, 0);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_texture() {
    Diff::new(entry!(
        0x00ba_37f0,
        effect_texture::set_texture(Ptr<ImageSpaceTexture>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, held) = engine(e, 1, 0);
        args![this, held].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_37f0,
        effect_texture::set_texture(Ptr<ImageSpaceTexture>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _held) = engine(e, 1, 0);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn borrow() {
    Diff::new(entry!(
        0x00ba_3840,
        effect_texture::borrow(Ptr<ImageSpaceTexture>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _held) = engine(e, 0, 0);
        let borrowed = object(e, 0);
        e.register_double(BORROW_RENDERED_00B6E110, move |_, _| borrowed.into_ret());
        args![this, 0x27u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn clear() {
    Diff::new(entry!(
        0x00ba_38b0,
        effect_texture::clear(Ptr<ImageSpaceTexture>)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _held) = engine(e, 1, 1);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn bind() {
    Diff::new(entry!(
        0x00ba_38f0,
        effect_texture::bind(Ptr<ImageSpaceTexture>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _held) = engine(e, 1, 0);
        let stage = e.mem.alloc(0x10);
        args![this, stage].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_38f0,
        effect_texture::bind(Ptr<ImageSpaceTexture>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _held) = engine(e, 1, 0);
        let stage = e.mem.alloc(0x10);
        e.set(this, ImageSpaceTexture::bIsRenderedTexture, 0);
        args![this, stage].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn assign() {
    Diff::new(entry!(
        0x00ba_3940,
        effect_texture::assign(
            Ptr<ImageSpaceTexture>,
            Ptr<ImageSpaceTexture>,
        ) -> Ptr<ImageSpaceTexture>
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _held) = engine(e, 0, 0);
        let source = e.new_object::<ImageSpaceTexture>();
        let other = object(e, 1);
        e.set(source, ImageSpaceTexture::bIsRenderedTexture, 1);
        e.set(source, ImageSpaceTexture::bIsTextureBorrowed, 1);
        e.set(source, ImageSpaceTexture::pTexture, other);
        e.set(source, ImageSpaceTexture::iFilterMode, 9);
        e.set(source, ImageSpaceTexture::iClampMode, 8);
        args![this, source].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_3940,
        effect_texture::assign(
            Ptr<ImageSpaceTexture>,
            Ptr<ImageSpaceTexture>,
        ) -> Ptr<ImageSpaceTexture>
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _) = engine(e, 0, 0);
        let source = e.new_object::<ImageSpaceTexture>();
        let first = object(e, 1);
        let second = object(e, 1);
        e.set(source, ImageSpaceTexture::pTexture, first);
        e.register_double(REFERENCE_DELETE, move |e, _| {
            e.mem.set_u32(source.addr() + 4, second);
            Ret::default()
        });
        args![this, source].to_vec()
    })
    .run()
    .assert_same();
}
