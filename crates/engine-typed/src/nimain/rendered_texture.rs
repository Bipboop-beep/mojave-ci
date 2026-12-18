//! `NiRenderedTexture`: constructor, RTTI, dimensions, factory and deleting destructor
//! (`00a7fb80`, `00a7fbd0`, `00a7fbe0`, `00a7fbf0`, `00a7fc00`, `00a7fd30`).

use super::helpers::{
    assign_ref_counted, copy_words, destruct_texture_base, init_texture_base, ni_new,
    ni_sized_delete,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const RENDERED_TEXTURE_RTTI: u32 = 0x011f_4ac4;
const RENDERED_TEXTURE_VTABLE: u32 = 0x0109_df8c;
const RENDERED_TEXTURE_SIZE: u32 = 0x48;

const FORCE_D3D_FORMAT: u32 = 0x011f_4ac0;
const FORCED_D3D_FORMAT: u32 = 0x011a_b3c8;
const RENDERED_TEXTURE_FLAG: u32 = 0x011a_b3c4;

const FIELD_FORMAT_PREFS: u32 = 0x18;
const FIELD_BUFFER: u32 = 0x30;
const FIELD_ALIAS_OFFSET: u32 = 0x34;
const FIELD_ALIAS_TEXTURE: u32 = 0x38;
const FIELD_MSAA: u32 = 0x3c;
const FIELD_RENDERED_FLAG: u32 = 0x40;
const FIELD_FORCE_D3D_FORMAT: u32 = 0x41;
const FIELD_FORCED_D3D_FORMAT: u32 = 0x44;

const BUFFER_WIDTH: u32 = 0x08;
const BUFFER_HEIGHT: u32 = 0x0c;

const SLOT_DELETING_DESTRUCTOR: u32 = 0x00;
const SLOT_RENDERER_FLAGS: u32 = 0xa0;
const SLOT_RENDERER_CREATE_TEXTURE: u32 = 0x140;

const FLAG_NON_POW2_FULL: u32 = 8;
const FLAG_NON_POW2_CONDITIONAL: u32 = 4;

// Typed from 00a7fb80
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    init_texture_base(e, this);
    let at = this.addr();
    e.mem.set_u32(at, RENDERED_TEXTURE_VTABLE);
    e.mem.set_u32(at + FIELD_BUFFER, 0);
    this
}

// Typed from 00a7fbd0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RENDERED_TEXTURE_RTTI)
}

// Typed from 00a7fbe0
pub fn get_width(e: &mut Engine, this: Ptr) -> u32 {
    let buffer = e.mem.u32(this.addr() + FIELD_BUFFER);
    if buffer == 0 {
        0
    } else {
        e.mem.u32(buffer + BUFFER_WIDTH)
    }
}

// Typed from 00a7fbf0
pub fn get_height(e: &mut Engine, this: Ptr) -> u32 {
    let buffer = e.mem.u32(this.addr() + FIELD_BUFFER);
    if buffer == 0 {
        0
    } else {
        e.mem.u32(buffer + BUFFER_HEIGHT)
    }
}

// Typed from 00a7fc00
#[allow(clippy::too_many_arguments)]
pub fn create(
    e: &mut Engine,
    _unused_0: u32,
    width: u32,
    height: u32,
    renderer: Ptr,
    format: Ptr,
    msaa: u32,
    alias_texture: u32,
    alias_offset: u32,
) -> Ptr {
    if renderer.is_null() {
        return Ptr::NULL;
    }
    let is_pow2 = |n: u32| n != 0 && n & n.wrapping_sub(1) == 0;
    if !(is_pow2(width) && is_pow2(height)) {
        let flags = e
            .vcall(renderer.addr(), SLOT_RENDERER_FLAGS, &args![])
            .u32();
        if flags & FLAG_NON_POW2_FULL == 0 {
            let flags = e
                .vcall(renderer.addr(), SLOT_RENDERER_FLAGS, &args![])
                .u32();
            if flags & FLAG_NON_POW2_CONDITIONAL == 0 {
                return Ptr::NULL;
            }
        }
    }
    let block = ni_new(e, RENDERED_TEXTURE_SIZE);
    let texture = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(super::FAMILY, 0x00a7_fb80, construct(e, Ptr::new(block)))
    };
    let at = texture.addr();
    copy_words(e, at.wrapping_add(FIELD_FORMAT_PREFS), format.addr(), 3);
    e.mem
        .set_u32(at.wrapping_add(FIELD_ALIAS_TEXTURE), alias_texture);
    e.mem
        .set_u32(at.wrapping_add(FIELD_ALIAS_OFFSET), alias_offset);
    let buffer = typed_call!(
        crate::render::FAMILY,
        0x00a8_f260,
        crate::render::buffer_2d::create(e, width, height)
    )
    .addr();
    assign_ref_counted(e, at.wrapping_add(FIELD_BUFFER), buffer);
    let force = e.mem.u8(FORCE_D3D_FORMAT);
    e.mem.set_u8(at.wrapping_add(FIELD_FORCE_D3D_FORMAT), force);
    let forced = e.mem.u32(FORCED_D3D_FORMAT);
    e.mem
        .set_u32(at.wrapping_add(FIELD_FORCED_D3D_FORMAT), forced);
    let rendered = e.mem.u8(RENDERED_TEXTURE_FLAG);
    e.mem.set_u8(at.wrapping_add(FIELD_RENDERED_FLAG), rendered);
    let created = e
        .vcall(
            renderer.addr(),
            SLOT_RENDERER_CREATE_TEXTURE,
            &args![texture, msaa],
        )
        .u8();
    if created == 0 {
        e.vcall(at, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
        return Ptr::NULL;
    }
    e.mem.set_u32(at.wrapping_add(FIELD_MSAA), msaa);
    e.mem.set_u32(at.wrapping_add(FIELD_ALIAS_TEXTURE), 0);
    texture
}

// Typed from 00a7fd30
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destruct_texture_base(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), RENDERED_TEXTURE_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_fb80, construct(Ptr) -> Ptr),
        entry!(0x00a7_fbd0, get_rtti() -> Ptr),
        entry!(0x00a7_fbe0, get_width(Ptr) -> u32),
        entry!(0x00a7_fbf0, get_height(Ptr) -> u32),
        entry!(
            0x00a7_fc00,
            create(u32, u32, u32, Ptr, Ptr, u32, u32, u32) -> Ptr
        ),
        entry!(0x00a7_fd30, scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
