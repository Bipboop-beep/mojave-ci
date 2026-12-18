//! `NiRenderedCubeMap`: dimensions, constructor, RTTI, destructor, factory and deleting
//! destructor (`00ee8220`..`00ee8440`, 7 functions).

use super::helpers::{
    assign_ref_counted, copy_words, destruct_texture_base, init_texture_base, ni_new,
    ni_sized_delete, release_ref,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const RENDERED_CUBE_MAP_RTTI: u32 = 0x0127_08e4;
const RENDERED_CUBE_MAP_VTABLE: u32 = 0x0110_102c;
const RENDERED_CUBE_MAP_SIZE: u32 = 0x64;

const FACE_COUNT: u32 = 6;
const FIELD_FORMAT_PREFS: u32 = 0x18;
const FIELD_BUFFER: u32 = 0x30;
const FIELD_RENDERED_FLAG: u32 = 0x40;
const FIELD_FORCE_D3D_FORMAT: u32 = 0x41;
const FIELD_FORCED_D3D_FORMAT: u32 = 0x44;
const FIELD_CURRENT_FACE: u32 = 0x48;
const FIELD_FACES: u32 = 0x4c;

const BUFFER_WIDTH: u32 = 0x08;
const BUFFER_HEIGHT: u32 = 0x0c;

const DEFAULT_BYTE_41: u32 = 0x011f_4ac0;
const DEFAULT_WORD_44: u32 = 0x011a_b3c8;
const DEFAULT_BYTE_40: u32 = 0x011a_b3c4;

const SLOT_DELETING_DESTRUCTOR: u32 = 0x00;
const SLOT_RENDERER_CREATE_CUBE_MAP: u32 = 0x148;

// Typed from 00ee8220
pub fn get_width(e: &mut Engine, this: Ptr) -> u32 {
    let face = e.mem.u32(this.addr() + FIELD_FACES);
    e.mem.u32(face.wrapping_add(BUFFER_WIDTH))
}

// Typed from 00ee8230
pub fn get_height(e: &mut Engine, this: Ptr) -> u32 {
    let face = e.mem.u32(this.addr() + FIELD_FACES);
    e.mem.u32(face.wrapping_add(BUFFER_HEIGHT))
}

// Typed from 00ee8240
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    init_texture_base(e, this);
    let base = this.addr();
    e.mem.set_u32(base + FIELD_BUFFER, 0);
    e.mem.set_u32(base, RENDERED_CUBE_MAP_VTABLE);
    for face in 0..FACE_COUNT {
        e.mem.set_u32(base + FIELD_FACES + 4 * face, 0);
    }
    e.mem.set_u32(base + FIELD_CURRENT_FACE, 0);
    this
}

// Typed from 00ee82a0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RENDERED_CUBE_MAP_RTTI)
}

// Typed from 00ee82b0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for face in (0..FACE_COUNT).rev() {
        let object = e.mem.u32(base + FIELD_FACES + 4 * face);
        if object != 0 {
            release_ref(e, object);
        }
    }
    destruct_texture_base(e, this);
}

// Typed from 00ee8330
pub fn create(e: &mut Engine, size: u32, renderer: Ptr, format: Ptr) -> Ptr {
    if renderer.is_null() || size == 0 || size & size.wrapping_sub(1) != 0 {
        return Ptr::NULL;
    }
    let block = ni_new(e, RENDERED_CUBE_MAP_SIZE);
    let cube = if block == 0 {
        0
    } else {
        typed_call!(super::FAMILY, 0x00ee_8240, construct(e, Ptr::new(block))).addr()
    };
    copy_words(e, cube.wrapping_add(FIELD_FORMAT_PREFS), format.addr(), 3);
    for face in 0..FACE_COUNT {
        let buffer = typed_call!(
            crate::render::FAMILY,
            0x00a8_f260,
            crate::render::buffer_2d::create(e, size, size)
        )
        .addr();
        assign_ref_counted(e, cube.wrapping_add(FIELD_FACES + 4 * face), buffer);
    }
    let byte = e.mem.u8(DEFAULT_BYTE_41);
    e.mem
        .set_u8(cube.wrapping_add(FIELD_FORCE_D3D_FORMAT), byte);
    let word = e.mem.u32(DEFAULT_WORD_44);
    e.mem
        .set_u32(cube.wrapping_add(FIELD_FORCED_D3D_FORMAT), word);
    let byte = e.mem.u8(DEFAULT_BYTE_40);
    e.mem.set_u8(cube.wrapping_add(FIELD_RENDERED_FLAG), byte);
    if e.vcall(renderer.addr(), SLOT_RENDERER_CREATE_CUBE_MAP, &args![cube])
        .bool()
    {
        return Ptr::new(cube);
    }
    e.vcall(cube, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
    Ptr::NULL
}

// Typed from 00ee8440
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00ee_82b0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), RENDERED_CUBE_MAP_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ee_8220, get_width(Ptr) -> u32),
        entry!(0x00ee_8230, get_height(Ptr) -> u32),
        entry!(0x00ee_8240, construct(Ptr) -> Ptr),
        entry!(0x00ee_82a0, get_rtti() -> Ptr),
        entry!(0x00ee_82b0, destruct(Ptr)),
        entry!(0x00ee_8330, create(u32, Ptr, Ptr) -> Ptr),
        entry!(0x00ee_8440, scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
