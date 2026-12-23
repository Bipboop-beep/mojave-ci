//! `NiSingleShaderMaterial` (`gamebryo-033`, 7 functions):
//! construction, cached shader lookup, unloading, creation, and teardown.

use super::helpers::{
    add_ref, empty_fixed_string, low_u8, name_release, ni_new, ni_sized_delete, release_ref,
};
use super::{material, shader_factory};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_SINGLE_SHADER_MATERIAL_RTTI: u32 = 0x011f_6048;
const NI_SINGLE_SHADER_MATERIAL_VTABLE: u32 = 0x010a_21dc;
const NI_SINGLE_SHADER_MATERIAL_SIZE: u32 = 0x18;

const FIELD_SHADER_NAME: u32 = 0x0c;
const FIELD_CACHED_SHADER: u32 = 0x10;
const FIELD_KEEP_LOADED: u32 = 0x14;

const FACTORY_RETRIEVE_SHADER_SLOT: u32 = 0x08;
const FACTORY_IS_DEFAULT_SLOT: u32 = 0x24;
const SHADER_IS_INITIALIZED_SLOT: u32 = 0x48;
const SHADER_INITIALIZE_SLOT: u32 = 0x4c;

const FIXED_STRING_FROM: u32 = 0x00a5_b690;

fn handle_for(e: &mut Engine, name: Ptr) -> u32 {
    if name.is_null() {
        empty_fixed_string(e)
    } else {
        e.call(FIXED_STRING_FROM, &args![name]).u32()
    }
}

// Typed from 00aa06e0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_SINGLE_SHADER_MATERIAL_RTTI)
}

// Typed from 00aa06f0
pub fn construct(e: &mut Engine, this: Ptr, name: Ptr, shader_name: Ptr, load: u8) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a8_f950,
        material::construct(e, this, name)
    );
    e.mem.set_u32(base, NI_SINGLE_SHADER_MATERIAL_VTABLE);
    let handle = handle_for(e, shader_name);
    e.mem.set_u32(base + FIELD_SHADER_NAME, handle);
    e.mem.set_u32(base + FIELD_CACHED_SHADER, 0);
    e.mem.set_u8(base + FIELD_KEEP_LOADED, 0);
    if load != 0 {
        let factory = typed_call!(super::FAMILY, 0x00a9_fff0, shader_factory::get_instance(e));
        let shader = e
            .vcall(
                factory,
                FACTORY_RETRIEVE_SHADER_SLOT,
                &args![shader_name, u32::MAX, 0u32],
            )
            .u32();
        if shader != 0 {
            add_ref(e, shader);
            release_ref(e, shader);
        }
    }
    this
}

// Typed from 00aa0770
#[allow(clippy::too_many_arguments)]
pub fn is_shader_current(
    e: &mut Engine,
    this: Ptr,
    shader: Ptr,
    _a2: u32,
    _a3: u32,
    _a4: u32,
    _a5: u32,
    _a6: u32,
) -> bool {
    if shader.is_null() {
        return false;
    }
    let name = typed_call!(
        crate::animation::FAMILY,
        0x00a6_2660,
        crate::animation::bspline::degree3_basis(e, shader)
    )
    .addr();
    e.mem.u32(name) == e.mem.u32(this.addr() + FIELD_SHADER_NAME)
}

// Typed from 00aa07a0
pub fn get_current_shader(
    e: &mut Engine,
    this: Ptr,
    _a1: u32,
    _a2: u32,
    _a3: u32,
    _a4: u32,
    implementation: u32,
) -> Ptr {
    let base = this.addr();
    let factory = typed_call!(super::FAMILY, 0x00a9_fff0, shader_factory::get_instance(e));
    let cached = e.mem.u32(base + FIELD_CACHED_SHADER);
    if cached != 0 {
        if engine_core::typed_call!(crate::shader::FAMILY, 0x00cc_0760, crate::shader::program_creator_hlsl::get_name(e, crate::word_as(cached)); registers cached).u32() == implementation {
            return Ptr::new(e.mem.u32(base + FIELD_CACHED_SHADER));
        }
        if implementation == u32::MAX {
            if factory == 0 {
                return Ptr::NULL;
            }
            let cached = e.mem.u32(base + FIELD_CACHED_SHADER);
            if e.vcall(factory, FACTORY_IS_DEFAULT_SLOT, &args![cached])
                .bool()
            {
                return Ptr::new(e.mem.u32(base + FIELD_CACHED_SHADER));
            }
        }
    }
    if factory == 0 {
        return Ptr::NULL;
    }
    let name = e.mem.u32(base + FIELD_SHADER_NAME);
    let shader = e
        .vcall(
            factory,
            FACTORY_RETRIEVE_SHADER_SLOT,
            &args![name, implementation, 1u32],
        )
        .u32();
    if shader == 0 {
        return Ptr::NULL;
    }
    if e.vcall(shader, SHADER_IS_INITIALIZED_SLOT, &args![]).bool()
        || e.vcall(shader, SHADER_INITIALIZE_SLOT, &args![]).bool()
    {
        return Ptr::new(shader);
    }
    Ptr::NULL
}

// Typed from 00aa0830
pub fn unload_shaders(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u8(base + FIELD_KEEP_LOADED) != 0 {
        return;
    }
    let shader = e.mem.u32(base + FIELD_CACHED_SHADER);
    if shader != 0 {
        release_ref(e, shader);
        e.mem.set_u32(base + FIELD_CACHED_SHADER, 0);
    }
}

// Typed from 00aa0870
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_SINGLE_SHADER_MATERIAL_VTABLE);
    let shader = e.mem.u32(base + FIELD_CACHED_SHADER);
    if shader != 0 {
        release_ref(e, shader);
    }
    let handle = e.mem.u32(base + FIELD_SHADER_NAME);
    name_release(e, handle);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_f810,
        crate::geometry::nimain_lifecycle::material_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, base, NI_SINGLE_SHADER_MATERIAL_SIZE);
    }
    this
}

// Typed from 00aa08d0
pub fn create(e: &mut Engine, shader_name: Ptr, load: u32) -> Ptr {
    e.with_stack(4, |e, slot| {
        let slot_addr = slot.addr();
        let handle = handle_for(e, shader_name);
        e.mem.set_u32(slot_addr, handle);
        let found = typed_call!(
            crate::geometry::FAMILY,
            0x00a8_fe20,
            crate::geometry::nimain_lifecycle::material_lookup(e, slot)
        );
        name_release(e, handle);
        if found != 0 {
            return Ptr::new(found);
        }
        let block = ni_new(e, NI_SINGLE_SHADER_MATERIAL_SIZE);
        if block == 0 {
            return Ptr::NULL;
        }
        let handle = handle_for(e, shader_name);
        e.mem.set_u32(slot_addr, handle);
        let material = typed_call!(
            super::FAMILY,
            0x00aa_06f0,
            construct(e, Ptr::new(block), slot, shader_name, low_u8(load))
        );
        let handle = e.mem.u32(slot_addr);
        name_release(e, handle);
        material
    })
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_06e0, get_rtti() -> Ptr),
        entry!(0x00aa_06f0, construct(Ptr, Ptr, Ptr, u8) -> Ptr),
        entry!(0x00aa_0770, is_shader_current(Ptr, Ptr, u32, u32, u32, u32, u32) -> bool),
        entry!(0x00aa_07a0, get_current_shader(Ptr, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00aa_0830, unload_shaders(Ptr)),
        entry!(0x00aa_0870, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00aa_08d0, create(Ptr, u32) -> Ptr),
    ]
}
