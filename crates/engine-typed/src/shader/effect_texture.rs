//! BSShader: effect texture.
use super::FAMILY;
use engine_core::prelude::*;

crate::image! {
    /// `ImageSpaceTexture` (Xbox PDB), using PC field offsets.
    pub struct ImageSpaceTexture / ImageSpaceTextureImage: 0x10 {
        0x00 bForceAniso: u8,
        0x01 bIsRenderedTexture: u8,
        0x02 bIsTextureBorrowed: u8,
        0x03 bytes_03: [u8; 1],
        0x04 pTexture: u32,
        0x08 iFilterMode: u32,
        0x0c iClampMode: u32,
    }
}

const TEXTURE_MANAGER_011F91A8: u32 = 0x011f_91a8;

const RENDERER_011F9508: u32 = 0x011f_9508;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

fn texture_of(e: &mut Engine, this: Ptr<ImageSpaceTexture>) -> u32 {
    if e.get(this, ImageSpaceTexture::bIsRenderedTexture) != 0 {
        let rendered = e.get(this, ImageSpaceTexture::pTexture);
        typed_call!(
            crate::scene::FAMILY,
            0x004b_c320,
            crate::scene::helpers::rendered_texture(e, crate::word_as(rendered), 0)
        )
    } else {
        e.get(this, ImageSpaceTexture::pTexture)
    }
}
// Typed from 00ba3780
pub fn texture(e: &mut Engine, this: Ptr<ImageSpaceTexture>) -> u32 {
    texture_of(e, this)
}

// Typed from 00ba37f0
pub fn set_texture(e: &mut Engine, this: Ptr<ImageSpaceTexture>, texture: u32) {
    super::bs_shader::assign_pointer(e, this.addr() + 4, texture);
    e.set(this, ImageSpaceTexture::bIsRenderedTexture, 0);
}

// Typed from 00ba3840
pub fn borrow(e: &mut Engine, this: Ptr<ImageSpaceTexture>, kind: u32) {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let manager = e.global::<u32>(TEXTURE_MANAGER_011F91A8);
    let texture = engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_e110,
        crate::shader::texture_lists::by_kind(
            e,
            crate::word_as(manager),
            crate::word_as(renderer),
            crate::word_as(kind),
            0,
            0,
            0
        )
    );
    super::bs_shader::assign_pointer(e, this.addr() + 4, texture);
    e.set(this, ImageSpaceTexture::bIsRenderedTexture, 1);
    e.set(this, ImageSpaceTexture::bIsTextureBorrowed, 1);
}

// Typed from 00ba38b0
pub fn clear(e: &mut Engine, this: Ptr<ImageSpaceTexture>) {
    super::bs_shader::clear_pointer(e, this.addr() + 4);
    e.set(this, ImageSpaceTexture::bIsRenderedTexture, 0);
    e.set(this, ImageSpaceTexture::iFilterMode, 0);
    e.set(this, ImageSpaceTexture::iClampMode, 0);
}

// Typed from 00ba38f0
pub fn bind(e: &mut Engine, this: Ptr<ImageSpaceTexture>, stage: u32) {
    let clamp = e.get(this, ImageSpaceTexture::iClampMode);
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(stage), crate::word_as(clamp))
    );
    let filter = e.get(this, ImageSpaceTexture::iFilterMode);
    typed_call!(
        FAMILY,
        0x00e7_def0,
        crate::shader::state::set_filter_mode(e, crate::word_as(stage), crate::word_as(filter))
    );
    let texture = texture_of(e, this);
    e.mem.set_u32(stage + 8, texture);
}

// Typed from 00ba3940
pub fn assign(
    e: &mut Engine,
    this: Ptr<ImageSpaceTexture>,
    source: Ptr<ImageSpaceTexture>,
) -> Ptr<ImageSpaceTexture> {
    let rendered = e.get(source, ImageSpaceTexture::bIsRenderedTexture);
    e.set(this, ImageSpaceTexture::bIsRenderedTexture, rendered);
    let borrowed = e.get(source, ImageSpaceTexture::bIsTextureBorrowed);
    e.set(this, ImageSpaceTexture::bIsTextureBorrowed, borrowed);
    let old = e.get(this, ImageSpaceTexture::pTexture);
    if old != e.get(source, ImageSpaceTexture::pTexture) {
        if old != 0 {
            super::bs_shader::release_reference(e, old);
        }
        let texture = e.get(source, ImageSpaceTexture::pTexture);
        e.set(this, ImageSpaceTexture::pTexture, texture);
        if texture != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![texture + 4]);
        }
    }
    let filter = e.get(source, ImageSpaceTexture::iFilterMode);
    e.set(this, ImageSpaceTexture::iFilterMode, filter);
    e.set(source, ImageSpaceTexture::bIsTextureBorrowed, 0);
    this
}
