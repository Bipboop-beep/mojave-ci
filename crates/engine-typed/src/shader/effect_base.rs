//! BSShader: effect base.
use engine_core::prelude::*;

use engine_core::types::NiTArray;
crate::image! {
    /// `ImageSpaceEffect` (Xbox PDB), using PC field offsets.
    pub struct ImageSpaceEffect / ImageSpaceEffectImage: 0x58 {
        0x00 vtable: u32,
        0x04 bIsActive: u8,
        0x05 bParamsChanged: u8,
        0x06 bytes_06: [u8; 2],
        0x08 pEffectList: Inline<NiTArray> = [u8; 16],
        0x18 pEffectParamList: Inline<NiTArray> = [u8; 16],
        0x28 pTextures: Inline<NiTArray> = [u8; 16],
        0x38 pEffectInputs: Inline<NiTArray> = [u8; 16],
        0x48 pEffectOutput: Inline<NiTArray> = [u8; 16],
    }
}

const VTABLE: u32 = 0x010b_7fe4;

const PRIMITIVE_ARRAY_VTABLE: u32 = 0x010b_9d24;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
// Typed from 00ba3ce0
pub fn delete_array(e: &mut Engine, this: Ptr<NiTArray>, flags: u32) -> Ptr<NiTArray> {
    let elements = e.get(this, NiTArray::m_pBase);
    e.mem.set_u32(this.addr(), PRIMITIVE_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(elements))
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00ba3d30
pub fn destroy(e: &mut Engine, this: Ptr<ImageSpaceEffect>) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    let inputs = base + ImageSpaceEffect::pEffectInputs.off;
    let mut index = 0u32;
    if e.mem.u16(inputs + 0xa) != 0 {
        loop {
            let elements = e.mem.u32(inputs + 4);
            let element = e.mem.u32(elements.wrapping_add(index * 4));
            if element != 0 {
                e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, element]);
                e.with_stack(4, |e, zero| {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x00ba_3aa0,
                        crate::scene::frame::texture_array_set_at(
                            e,
                            crate::word_as(inputs),
                            crate::word_as(index),
                            crate::word_as(zero)
                        )
                    );
                });
            }
            index += 1;
            if index >= u32::from(e.mem.u16(inputs + 0xa)) {
                break;
            }
        }
    }
    for member in [0x48u32, 0x38, 0x28, 0x18, 0x08] {
        let elements = e.mem.u32(base + member + 4);
        e.mem.set_u32(base + member, PRIMITIVE_ARRAY_VTABLE);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, crate::word_as(elements))
        );
    }
}
