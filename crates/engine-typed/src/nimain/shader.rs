//! `NiShader` (9), `NiShaderDeclaration` (1), `NiShaderLibrary` (1), and
//! `NiShaderLibraryDesc` (2) (`gamebryo-033`, 13 functions).

use super::helpers::{
    name_release, ni_sized_delete, INTERLOCKED_DECREMENT, NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use super::object;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_SHADER_RTTI: u32 = 0x011f_5d08;
const NI_SHADER_VTABLE: u32 = 0x0109_f584;
const NI_SHADER_SIZE: u32 = 0x14;
const FIELD_SHADER_NAME: u32 = 0x08;
const FIELD_SHADER_INITIALIZED: u32 = 0x10;

const NI_SHADER_DECLARATION_VTABLE: u32 = 0x0110_11ec;
const NI_SHADER_DECLARATION_SIZE: u32 = 0x08;
const DECL_ENTRIES: u32 = 0x0c;
const DECL_ENTRY_COUNT: u32 = 0x14;
const DECL_KIND_ZERO_HEADER: u32 = 0x8e4;
const DECL_KIND_TWO_HEADER: u32 = 0x8e6;
const DECL_ENTRY_WORD: u32 = 0x18;

const LIBRARY_NAME: u32 = 0x08;
const LIBRARY_DESC_SHADERS: u32 = 0x3c;
const LIBRARY_DESC_SHADER_COUNT: u32 = 0x44;

fn shader_destruct_body(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NI_SHADER_VTABLE);
    let name = e.mem.u32(base + FIELD_SHADER_NAME);
    name_release(e, name);
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

// Typed from 00a8f480
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_SHADER_RTTI)
}

// Typed from 00a8f3d0
pub fn initialize(e: &mut Engine, this: Ptr) -> bool {
    e.mem.set_u8(this.addr() + FIELD_SHADER_INITIALIZED, 1);
    true
}

// Typed from 00a8f3e0
#[allow(clippy::too_many_arguments)]
pub fn stub_ret_0_7(
    _e: &mut Engine,
    _this: Ptr,
    _a0: u32,
    _a1: u32,
    _a2: u32,
    _a3: u32,
    _a4: u32,
    _a5: u32,
    _a6: u32,
) -> u32 {
    0
}

// Typed from 00a8f3f0
#[allow(clippy::too_many_arguments)]
pub fn stub_ret_0_8(
    _e: &mut Engine,
    _this: Ptr,
    _a0: u32,
    _a1: u32,
    _a2: u32,
    _a3: u32,
    _a4: u32,
    _a5: u32,
    _a6: u32,
    _a7: u32,
) -> u32 {
    0
}

// Typed from 00a8f400
pub fn prepare_geometry_for_rendering(
    _e: &mut Engine,
    _this: Ptr,
    _a0: u32,
    _a1: u32,
    _a2: u32,
    _a3: u32,
) -> u32 {
    0
}

// Typed from 00a8f410
pub fn stub_ret_0_2(_e: &mut Engine, _this: Ptr, _a0: u32, _a1: u32) -> u32 {
    0
}

// Typed from 00a8f420
#[allow(clippy::too_many_arguments)]
pub fn set_alpha_override(
    _e: &mut Engine,
    _this: Ptr,
    _a0: u32,
    _a1: u32,
    _a2: u32,
    _a3: u32,
    _a4: u32,
    _a5: u32,
) -> bool {
    false
}

// Typed from 00a8f490
pub fn destruct(e: &mut Engine, this: Ptr) {
    shader_destruct_body(e, this);
}

// Typed from 00a8f4d0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    shader_destruct_body(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_SHADER_SIZE);
    }
    this
}

// Typed from 00ee8850
pub fn declaration_entry_total(e: &mut Engine, this: Ptr, kind: u32) -> u32 {
    let base = this.addr();
    let mut total = match kind {
        0 => u32::from(e.mem.u16(base + DECL_KIND_ZERO_HEADER)) << 16,
        2 => u32::from(e.mem.u16(base + DECL_KIND_TWO_HEADER)) << 16,
        _ => 0,
    };
    let mut i = 0u32;
    while i < e.mem.u32(base + DECL_ENTRY_COUNT) {
        let entry = e
            .mem
            .u32(e.mem.u32(base + DECL_ENTRIES).wrapping_add(4 * i));
        if entry != 0 {
            let word = typed_call!(
                super::FAMILY,
                0x00ee_a4e0,
                declaration_entry_word(e, Ptr::new(entry))
            );
            total = total.wrapping_add(u32::from(word));
        }
        i += 1;
    }
    total
}

// Typed from 00ee88b0
pub fn declaration_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    e.mem.set_u32(this.addr(), NI_SHADER_DECLARATION_VTABLE);
    this
}

// Typed from 00ee88d0
pub fn declaration_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_SHADER_DECLARATION_VTABLE);
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00eea4e0
pub fn declaration_entry_word(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + DECL_ENTRY_WORD)
}

// Typed from 00ee88e0
pub fn declaration_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_SHADER_DECLARATION_VTABLE);
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_SHADER_DECLARATION_SIZE);
    }
    this
}

// Typed from 00d47a30
pub fn library_get_name(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(LIBRARY_NAME))
}

// Typed from 00a9ffd0
pub fn library_desc_get_shader_count(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u16(this.addr() + LIBRARY_DESC_SHADER_COUNT))
}

// Typed from 00a9ffe0
pub fn library_desc_get_shader_desc(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    let descs = e.mem.u32(this.addr() + LIBRARY_DESC_SHADERS);
    Ptr::new(e.mem.u32(descs.wrapping_add(index.wrapping_mul(4))))
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_f3d0, initialize(Ptr) -> bool),
        entry!(0x00a8_f3e0, stub_ret_0_7(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00a8_f3f0, stub_ret_0_8(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00a8_f400, prepare_geometry_for_rendering(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00a8_f410, stub_ret_0_2(Ptr, u32, u32) -> u32),
        entry!(0x00a8_f420, set_alpha_override(Ptr, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x00a8_f480, get_rtti() -> Ptr),
        entry!(0x00a8_f490, destruct(Ptr)),
        entry!(0x00a8_f4d0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_ffd0, library_desc_get_shader_count(Ptr) -> u32),
        entry!(0x00a9_ffe0, library_desc_get_shader_desc(Ptr, u32) -> Ptr),
        entry!(0x00d4_7a30, library_get_name(Ptr) -> u32),
        entry!(0x00ee_8850, declaration_entry_total(Ptr, u32) -> u32),
        entry!(0x00ee_88b0, declaration_construct(Ptr) -> Ptr),
        entry!(0x00ee_88d0, declaration_destruct(Ptr)),
        entry!(0x00ee_88e0, declaration_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ee_a4e0, declaration_entry_word(Ptr) -> u16),
    ]
}
