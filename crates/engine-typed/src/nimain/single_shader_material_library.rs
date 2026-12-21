//! `NiSingleShaderMaterialLibrary` (`gamebryo-033`, 9 functions):
//! library construction, shutdown, material enumeration, lookup, and teardown.

use super::helpers::{
    empty_fixed_string, name_add_ref, name_release, ni_sized_delete, INTERLOCKED_INCREMENT,
    NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use super::{shader, shader_factory, single_shader_material};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_SINGLE_SHADER_MATERIAL_LIBRARY_VTABLE: u32 = 0x0109_f7b4;
const NI_MATERIAL_LIBRARY_VTABLE: u32 = 0x0109_f7f4;
const NI_SINGLE_SHADER_MATERIAL_LIBRARY_SIZE: u32 = 0x14;
const LIBRARY_NAME_LITERAL: u32 = 0x0109_f7d0;
const LIBRARY_SLOT: u32 = 0x011f_5e40;
const LIBRARY_LIST: u32 = 0x011f_5e44;

const FIELD_NAME: u32 = 0x08;
const FIELD_CURRENT_LIBRARY: u32 = 0x0c;
const FIELD_CURRENT_INDEX: u32 = 0x10;

const GET_FIXED_STRING: u32 = 0x00a5_b690;

const FACTORY_FIRST_LIBRARY_SLOT: u32 = 0x38;
const FACTORY_NEXT_LIBRARY_SLOT: u32 = 0x3c;
const LIBRARY_DESC_SLOT: u32 = 0x14;
const SHADER_DESC_NAME_SLOT: u32 = 0x08;

fn shader_count(e: &mut Engine, desc: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a9_ffd0,
        shader::library_desc_get_shader_count(e, Ptr::new(desc))
    )
}

fn library_desc(e: &mut Engine, library: u32) -> u32 {
    e.vcall(library, LIBRARY_DESC_SLOT, &args![]).u32()
}

// Typed from 00a8fac0
pub fn get_first_material_desc(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let factory = typed_call!(super::FAMILY, 0x00a9_fff0, shader_factory::get_instance(e));
    let library = e.vcall(factory, FACTORY_FIRST_LIBRARY_SLOT, &args![]).u32();
    e.mem.set_u32(base + FIELD_CURRENT_LIBRARY, library);
    e.mem.set_u32(base + FIELD_CURRENT_INDEX, 0);
    if library == 0 {
        return Ptr::NULL;
    }
    let mut desc = library_desc(e, library);
    while shader_count(e, desc) == 0 {
        let library = e.vcall(factory, FACTORY_NEXT_LIBRARY_SLOT, &args![]).u32();
        e.mem.set_u32(base + FIELD_CURRENT_LIBRARY, library);
        e.mem.set_u32(base + FIELD_CURRENT_INDEX, 0);
        desc = library_desc(e, library);
    }
    if desc == 0 || shader_count(e, desc) == 0 {
        return Ptr::NULL;
    }
    let index = e.mem.u32(base + FIELD_CURRENT_INDEX);
    typed_call!(
        super::FAMILY,
        0x00a9_ffe0,
        shader::library_desc_get_shader_desc(e, Ptr::new(desc), index)
    )
}

// Typed from 00a8fb50
pub fn get_next_material_desc(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let factory = typed_call!(super::FAMILY, 0x00a9_fff0, shader_factory::get_instance(e));
    let mut library = e.vcall(factory, FACTORY_FIRST_LIBRARY_SLOT, &args![]).u32();
    while library != e.mem.u32(base + FIELD_CURRENT_LIBRARY) {
        library = e.vcall(factory, FACTORY_NEXT_LIBRARY_SLOT, &args![]).u32();
    }
    let index = e.mem.u32(base + FIELD_CURRENT_INDEX).wrapping_add(1);
    e.mem.set_u32(base + FIELD_CURRENT_INDEX, index);
    if library == 0 {
        return Ptr::NULL;
    }
    let mut desc;
    loop {
        desc = library_desc(e, library);
        if desc != 0 && shader_count(e, desc) > e.mem.u32(base + FIELD_CURRENT_INDEX) {
            break;
        }
        library = e.vcall(factory, FACTORY_NEXT_LIBRARY_SLOT, &args![]).u32();
        e.mem.set_u32(base + FIELD_CURRENT_LIBRARY, library);
        e.mem.set_u32(base + FIELD_CURRENT_INDEX, 0);
        if library == 0 {
            break;
        }
    }
    if e.mem.u32(base + FIELD_CURRENT_LIBRARY) == 0 || desc == 0 {
        return Ptr::NULL;
    }
    let index = e.mem.u32(base + FIELD_CURRENT_INDEX);
    if shader_count(e, desc) <= index {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a9_ffe0,
        shader::library_desc_get_shader_desc(e, Ptr::new(desc), index)
    )
}

// Typed from 00a8fbf0
pub fn get_material_name(e: &mut Engine, _this: Ptr, index: u32) -> Ptr {
    let mut total = 0u32;
    let factory = typed_call!(super::FAMILY, 0x00a9_fff0, shader_factory::get_instance(e));
    let mut library = e.vcall(factory, FACTORY_FIRST_LIBRARY_SLOT, &args![]).u32();
    while library != 0 {
        let desc = library_desc(e, library);
        if desc != 0 {
            if shader_count(e, desc).wrapping_add(total) > index {
                let shader = typed_call!(
                    super::FAMILY,
                    0x00a9_ffe0,
                    shader::library_desc_get_shader_desc(
                        e,
                        Ptr::new(desc),
                        index.wrapping_sub(total)
                    )
                )
                .addr();
                return e.vcall(shader, SHADER_DESC_NAME_SLOT, &args![]).ptr();
            }
            total = total.wrapping_add(shader_count(e, desc));
        }
        library = e.vcall(factory, FACTORY_NEXT_LIBRARY_SLOT, &args![]).u32();
    }
    Ptr::NULL
}

// Typed from 00a8fc70
pub fn get_material_count(e: &mut Engine, _this: Ptr) -> u32 {
    let factory = typed_call!(super::FAMILY, 0x00a9_fff0, shader_factory::get_instance(e));
    if factory == 0 {
        return 0;
    }
    let mut total = 0u32;
    let mut library = e.vcall(factory, FACTORY_FIRST_LIBRARY_SLOT, &args![]).u32();
    while library != 0 {
        let desc = library_desc(e, library);
        if desc != 0 {
            total = total.wrapping_add(shader_count(e, desc));
        }
        library = e.vcall(factory, FACTORY_NEXT_LIBRARY_SLOT, &args![]).u32();
    }
    total
}

// Typed from 00a8fcc0
pub fn sdm_shutdown(e: &mut Engine) {
    let object = e.mem.u32(LIBRARY_SLOT);
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
    e.mem.set_u32(LIBRARY_SLOT, 0);
}

// Typed from 00a8fce0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let name = e.call(GET_FIXED_STRING, &args![LIBRARY_NAME_LITERAL]).u32();
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), name);
        typed_call!(
            super::FAMILY,
            0x00a8_fe70,
            material_library_construct(e, this, local)
        );
        let handle = e.mem.u32(local.addr());
        name_release(e, handle);
    });
    e.mem.set_u32(this.addr() + FIELD_CURRENT_LIBRARY, 0);
    e.mem.set_u32(this.addr() + FIELD_CURRENT_INDEX, 0);
    e.mem
        .set_u32(this.addr(), NI_SINGLE_SHADER_MATERIAL_LIBRARY_VTABLE);
    this
}

// Typed from 00a8fd30
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem
        .set_u32(base, NI_SINGLE_SHADER_MATERIAL_LIBRARY_VTABLE);
    e.mem.set_u32(base + FIELD_CURRENT_LIBRARY, 0);
    e.mem.set_u32(base + FIELD_CURRENT_INDEX, 0);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_fdb0,
        crate::geometry::nimain_lifecycle::material_library_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, base, NI_SINGLE_SHADER_MATERIAL_LIBRARY_SIZE);
    }
    this
}

// Typed from 00a8fd60
pub fn get_material(e: &mut Engine, _this: Ptr, name: Ptr) -> Ptr {
    let handle = e.mem.u32(name.addr());
    typed_call!(
        super::FAMILY,
        0x00aa_08d0,
        single_shader_material::create(e, Ptr::new(handle), 1)
    )
}

// Typed from 00a8fe70
pub fn material_library_construct(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(base, NI_MATERIAL_LIBRARY_VTABLE);
    let empty = empty_fixed_string(e);
    e.mem.set_u32(base + FIELD_NAME, empty);
    let handle = e.mem.u32(name.addr());
    if empty != handle {
        name_add_ref(e, handle);
        let current = e.mem.u32(base + FIELD_NAME);
        name_release(e, current);
        e.mem.set_u32(base + FIELD_NAME, handle);
    }
    let capacity = e.mem.u32(LIBRARY_LIST + 4);
    if e.mem.u32(LIBRARY_LIST + 8) == capacity {
        let grown = if capacity == 0 {
            1
        } else {
            capacity.wrapping_add(capacity)
        };
        engine_core::typed_call!(
            crate::misc_arrays::FAMILY,
            0x00a3_11e0,
            crate::misc_arrays::arrays::resize_word_set(e, LIBRARY_LIST, grown)
        );
    }
    let data = e.mem.u32(LIBRARY_LIST);
    let count = e.mem.u32(LIBRARY_LIST + 8);
    e.mem
        .set_u32(data.wrapping_add(count.wrapping_mul(4)), base);
    e.mem.set_u32(LIBRARY_LIST + 8, count.wrapping_add(1));
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_fac0, get_first_material_desc(Ptr) -> Ptr),
        entry!(0x00a8_fb50, get_next_material_desc(Ptr) -> Ptr),
        entry!(0x00a8_fbf0, get_material_name(Ptr, u32) -> Ptr),
        entry!(0x00a8_fc70, get_material_count(Ptr) -> u32),
        entry!(0x00a8_fcc0, sdm_shutdown()),
        entry!(0x00a8_fce0, construct(Ptr) -> Ptr),
        entry!(0x00a8_fd30, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_fd60, get_material(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_fe70, material_library_construct(Ptr, Ptr) -> Ptr),
    ]
}
